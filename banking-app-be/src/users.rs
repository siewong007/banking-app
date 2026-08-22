// User management handlers

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::auth_middleware::AuthUser;
use crate::db::DbPool;
use crate::models::{User, UserResponse};
use crate::schema::users;

#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

pub async fn get_users(
    State(pool): State<DbPool>,
) -> Result<Json<ApiResponse<Vec<UserResponse>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    let users_list = users::table
        .load::<User>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to fetch users: {}", e),
                }),
            )
        })?;

    let response: Vec<UserResponse> = users_list.into_iter().map(UserResponse::from).collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(response),
        message: "Users fetched successfully".to_string(),
    }))
}

pub async fn get_user(
    State(pool): State<DbPool>,
    Path(user_id): Path<i64>,
) -> Result<Json<ApiResponse<UserResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    let user = users::table
        .find(user_id)
        .first::<User>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "User not found".to_string(),
                }),
            )
        })?;

    Ok(Json(ApiResponse {
        success: true,
        data: Some(UserResponse::from(user)),
        message: "User fetched successfully".to_string(),
    }))
}

// Update current user profile (for regular users)
pub async fn update_user_profile(
    AuthUser(claims): crate::auth_middleware::AuthUser,
    State(pool): State<DbPool>,
    Json(req): Json<UpdateProfileRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Database error: {}", e),
            }),
        )
    })?;

    // Validate user exists
    let _existing_user = users::table
        .find(&claims.sub)
        .first::<User>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "User not found".to_string(),
                }),
            )
        })?;

    // Create update data structure
    use diesel::prelude::*;

    // Update individual fields if provided
    if let Some(fname) = &req.first_name {
        diesel::update(users::table.find(&claims.sub))
            .set(users::first_name.eq(fname))
            .execute(&mut conn)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        success: false,
                        data: None,
                        message: format!("Failed to update first name: {}", e),
                    }),
                )
            })?;
    }

    if let Some(lname) = &req.last_name {
        diesel::update(users::table.find(&claims.sub))
            .set(users::last_name.eq(lname))
            .execute(&mut conn)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        success: false,
                        data: None,
                        message: format!("Failed to update last name: {}", e),
                    }),
                )
            })?;
    }

    if let Some(phone) = &req.phone {
        diesel::update(users::table.find(&claims.sub))
            .set(users::phone.eq(phone))
            .execute(&mut conn)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        success: false,
                        data: None,
                        message: format!("Failed to update phone: {}", e),
                    }),
                )
            })?;
    }

    if let Some(address) = &req.address {
        diesel::update(users::table.find(&claims.sub))
            .set(users::address.eq(address))
            .execute(&mut conn)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        success: false,
                        data: None,
                        message: format!("Failed to update address: {}", e),
                    }),
                )
            })?;
    }

    // Fetch updated user
    let updated_user = users::table
        .find(&claims.sub)
        .first::<User>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Failed to fetch updated user".to_string(),
                }),
            )
        })?;

    Ok(Json(ApiResponse {
        success: true,
        data: Some(UserResponse::from(updated_user)),
        message: "Profile updated successfully".to_string(),
    }))
}
