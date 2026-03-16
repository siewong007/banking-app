// Authentication handlers

use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use chrono::Utc;

use crate::db::DbPool;
use crate::jwt::create_jwt;
use crate::models::{NewUser, User, UserResponse};
use crate::schema::{users, refresh_tokens};
use crate::auth_middleware::AuthUser;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub success: bool,
    pub data: Option<AuthData>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct AuthData {
    pub token: String,
    pub user: UserResponse,
}

pub async fn login(
    State(pool): State<DbPool>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<AuthResponse>)> {
    // Get connection from pool
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AuthResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    // Find user by email
    let user = users::table
        .filter(users::email.eq(&req.email))
        .first::<User>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(AuthResponse {
                    success: false,
                    data: None,
                    message: "Invalid credentials".to_string(),
                }),
            )
        })?;

    // Verify password
    let valid = bcrypt::verify(&req.password, &user.password_hash).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AuthResponse {
                success: false,
                data: None,
                message: "Password verification failed".to_string(),
            }),
        )
    })?;

    if !valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(AuthResponse {
                success: false,
                data: None,
                message: "Invalid credentials".to_string(),
            }),
        ));
    }

    // Check if user is active
    if !user.is_active {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(AuthResponse {
                success: false,
                data: None,
                message: "Account is inactive".to_string(),
            }),
        ));
    }

    // Create JWT token
    let token = create_jwt(user.id.clone(), user.email.clone(), user.role.clone()).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AuthResponse {
                success: false,
                data: None,
                message: "Failed to create token".to_string(),
            }),
        )
    })?;

    Ok(Json(AuthResponse {
        success: true,
        data: Some(AuthData {
            token,
            user: UserResponse::from(user),
        }),
        message: "Login successful".to_string(),
    }))
}

pub async fn register(
    State(pool): State<DbPool>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<AuthResponse>)> {
    // Get connection from pool
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AuthResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    // Check if email already exists
    let existing = users::table
        .filter(users::email.eq(&req.email))
        .first::<User>(&mut conn)
        .optional()
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AuthResponse {
                    success: false,
                    data: None,
                    message: format!("Database error: {}", e),
                }),
            )
        })?;

    if existing.is_some() {
        return Err((
            StatusCode::CONFLICT,
            Json(AuthResponse {
                success: false,
                data: None,
                message: "Email already registered".to_string(),
            }),
        ));
    }

    // Hash password
    let password_hash = bcrypt::hash(&req.password, bcrypt::DEFAULT_COST).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AuthResponse {
                success: false,
                data: None,
                message: "Password hashing failed".to_string(),
            }),
        )
    })?;

    // Create new user
    let new_user = NewUser {
        email: req.email,
        password_hash,
        first_name: req.first_name,
        last_name: req.last_name,
        phone: req.phone,
        date_of_birth: None,
        address: None,
    };

    let user = diesel::insert_into(users::table)
        .values(&new_user)
        .get_result::<User>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AuthResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to create user: {}", e),
                }),
            )
        })?;

    // Create JWT token
    let token = create_jwt(user.id.clone(), user.email.clone(), user.role.clone()).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AuthResponse {
                success: false,
                data: None,
                message: "Failed to create token".to_string(),
            }),
        )
    })?;

    Ok(Json(AuthResponse {
        success: true,
        data: Some(AuthData {
            token,
            user: UserResponse::from(user),
        }),
        message: "Registration successful".to_string(),
    }))
}

pub async fn logout(
    State(pool): State<DbPool>,
    auth_user: AuthUser,
) -> Result<Json<AuthResponse>, (StatusCode, Json<AuthResponse>)> {
    // Get connection from pool
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(AuthResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    // Revoke all refresh tokens for this user
    let updated = diesel::update(refresh_tokens::table)
        .filter(refresh_tokens::user_id.eq(&auth_user.0.sub))
        .filter(refresh_tokens::is_revoked.eq(false))
        .set((
            refresh_tokens::is_revoked.eq(true),
            refresh_tokens::last_used_at.eq(Some(Utc::now())),
        ))
        .execute(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AuthResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to revoke tokens: {}", e),
                }),
            )
        })?;

    Ok(Json(AuthResponse {
        success: true,
        data: None,
        message: format!("Logged out successfully. {} token(s) revoked.", updated),
    }))
}
