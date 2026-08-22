// Account management handlers

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::auth_middleware::AuthUser;
use crate::db::DbPool;
use crate::models::{Account, NewAccount, AccountResponse};
use crate::schema::{accounts};

// Response structures
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

// Get all accounts for the authenticated user
pub async fn get_accounts(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<ApiResponse<Vec<AccountResponse>>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    // Extract user_id from JWT claims
    let user_id = &claims.sub;

    let user_accounts = accounts::table
        .filter(accounts::user_id.eq(user_id))
        .filter(accounts::is_active.eq(true))
        .load::<Account>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to fetch accounts: {}", e),
                }),
            )
        })?;

    let account_responses: Vec<AccountResponse> = user_accounts
        .into_iter()
        .map(AccountResponse::from)
        .collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(account_responses),
        message: "Accounts fetched successfully".to_string(),
    }))
}

// Get account by ID
pub async fn get_account(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Path(account_id): Path<i64>,
) -> Result<Json<ApiResponse<AccountResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    // Extract user_id from JWT claims
    let user_id = &claims.sub;

    let account = accounts::table
        .find(account_id)
        .filter(accounts::user_id.eq(user_id))
        .first::<Account>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Account not found".to_string(),
                }),
            )
        })?;

    Ok(Json(ApiResponse {
        success: true,
        data: Some(AccountResponse::from(account)),
        message: "Account fetched successfully".to_string(),
    }))
}

// Create new account
#[derive(Debug, Deserialize)]
pub struct CreateAccountRequest {
    pub account_type: String,
    pub currency: Option<String>,
}

pub async fn create_account(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Json(req): Json<CreateAccountRequest>,
) -> Result<Json<ApiResponse<AccountResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    let user_id = &claims.sub;

    // Generate unique account number
    let account_number = format!("{:010}", Uuid::new_v4().simple());

    let new_account = NewAccount {
        user_id: *user_id,
        account_number,
        account_type: req.account_type,
        currency: req.currency.unwrap_or_else(|| "MYR".to_string()),
        balance: BigDecimal::from_str("0.00").unwrap(),
    };

    let account = diesel::insert_into(accounts::table)
        .values(&new_account)
        .get_result::<Account>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to create account: {}", e),
                }),
            )
        })?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(Json(ApiResponse {
        success: true,
        data: Some(AccountResponse::from(account)),
        message: "Account created successfully".to_string(),
    }))
}

// Update account
#[derive(Debug, Deserialize, AsChangeset)]
#[diesel(table_name = accounts)]
pub struct UpdateAccountRequest {
    pub is_active: Option<bool>,
}

pub async fn update_account(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Path(account_id): Path<i64>,
    Json(req): Json<UpdateAccountRequest>,
) -> Result<Json<ApiResponse<AccountResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    let user_id = &claims.sub;

    // Get current account
    let _current_account = accounts::table
        .find(account_id)
        .filter(accounts::user_id.eq(user_id))
        .first::<Account>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Account not found".to_string(),
                }),
            )
        })?;

    // Update account
    let account = diesel::update(accounts::table.find(account_id))
        .set(req)
        .get_result::<Account>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to update account: {}", e),
                }),
            )
        })?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(Json(ApiResponse {
        success: true,
        data: Some(AccountResponse::from(account)),
        message: "Account updated successfully".to_string(),
    }))
}

// Delete account (soft delete by setting is_active = false)
pub async fn delete_account(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Path(account_id): Path<i64>,
) -> Result<Json<ApiResponse<String>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    let user_id = &claims.sub;

    // Get current account
    let current_account = accounts::table
        .find(account_id)
        .filter(accounts::user_id.eq(user_id))
        .first::<Account>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Account not found".to_string(),
                }),
            )
        })?;

    // Check if account has balance
    use bigdecimal::ToPrimitive;
    let balance: f64 = current_account.balance.to_f64().unwrap_or(0.0);
    if balance > 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Cannot delete account with balance. Please transfer funds first.".to_string(),
            }),
        ));
    }

    let _old_values = serde_json::json!({
        "account_number": current_account.account_number,
        "account_type": current_account.account_type,
        "currency": current_account.currency,
        "balance": current_account.balance,
        "is_active": current_account.is_active,
    });

    // Soft delete by setting is_active = false
    diesel::update(accounts::table.find(account_id))
        .set(accounts::is_active.eq(false))
        .execute(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to delete account: {}", e),
                }),
            )
        })?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(Json(ApiResponse {
        success: true,
        data: Some("Account deleted successfully".to_string()),
        message: "Account deleted successfully".to_string(),
    }))
}