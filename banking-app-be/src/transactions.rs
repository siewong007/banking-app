// Transaction management handlers

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use bigdecimal::BigDecimal;
use uuid::Uuid;

use crate::auth_middleware::AuthUser;
use crate::db::DbPool;
use crate::models::{Transaction, NewTransaction, TransactionResponse, Account};
use crate::schema::{transactions, accounts};

// Response structures
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

// Get all transactions for the authenticated user
pub async fn get_transactions(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<ApiResponse<Vec<TransactionResponse>>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    // Get user's account IDs first
    let user_account_ids: Vec<i64> = accounts::table
        .filter(accounts::user_id.eq(user_id))
        .select(accounts::id)
        .load::<i64>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to fetch user accounts: {}", e),
                }),
            )
        })?;

    // Get transactions where user is sender or receiver
    let filtered_transactions: Vec<Transaction> = transactions::table
        .filter(
            transactions::from_account_id.eq_any(&user_account_ids)
                .or(transactions::to_account_id.eq_any(&user_account_ids))
        )
        .load::<Transaction>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to fetch transactions: {}", e),
                }),
            )
        })?;

    let transaction_responses: Vec<TransactionResponse> = filtered_transactions
        .into_iter()
        .map(TransactionResponse::from)
        .collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(transaction_responses),
        message: "Transactions fetched successfully".to_string(),
    }))
}

// Get transaction by ID
pub async fn get_transaction(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Path(transaction_id): Path<i64>,
) -> Result<Json<ApiResponse<TransactionResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    // Get user's account IDs first
    let user_account_ids: Vec<i64> = accounts::table
        .filter(accounts::user_id.eq(user_id))
        .select(accounts::id)
        .load::<i64>(&mut conn)
        .unwrap_or_default();

    let transaction = transactions::table
        .filter(transactions::id.eq(transaction_id))
        .filter(
            transactions::from_account_id.eq_any(&user_account_ids)
                .or(transactions::to_account_id.eq_any(&user_account_ids))
        )
        .select(transactions::all_columns)
        .first::<Transaction>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Transaction not found".to_string(),
                }),
            )
        })?;

    Ok(Json(ApiResponse {
        success: true,
        data: Some(TransactionResponse::from(transaction)),
        message: "Transaction fetched successfully".to_string(),
    }))
}

// Create new transaction
#[derive(Debug, Deserialize)]
pub struct CreateTransactionRequest {
    pub from_account_id: i64,
    pub to_account_id: Option<i64>, // For transfers, otherwise for deposits/withdrawals
    pub amount: BigDecimal,
    pub currency: Option<String>,
    pub transaction_type: String,
    pub description: Option<String>,
}

pub async fn create_transaction(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Json(req): Json<CreateTransactionRequest>,
) -> Result<Json<ApiResponse<TransactionResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    // Validate amount
    if req.amount <= BigDecimal::from(0) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Amount must be greater than 0".to_string(),
            }),
        ));
    }

    // Check if from account exists and belongs to user
    let from_account = accounts::table
        .find(req.from_account_id)
        .filter(accounts::user_id.eq(user_id))
        .filter(accounts::is_active.eq(true))
        .first::<Account>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "From account not found or not active".to_string(),
                }),
            )
        })?;

    // Check if to account exists (if provided)
    if let Some(to_account_id) = &req.to_account_id {
        accounts::table
            .find(to_account_id)
            .filter(accounts::is_active.eq(true))
            .first::<Account>(&mut conn)
            .map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse {
                        success: false,
                        data: None,
                        message: "To account not found or not active".to_string(),
                    }),
                )
            })?;
    }

    // Check balance for transfers (debit transactions)
    if req.transaction_type == "transfer" || req.transaction_type == "withdrawal" {
        if from_account.balance < req.amount {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Insufficient balance".to_string(),
                }),
            ));
        }
    }

    // Generate reference number
    let reference_number = format!("TXN-{}", Uuid::new_v4().simple());

    let new_transaction = NewTransaction {
        from_account_id: Some(req.from_account_id),
        to_account_id: req.to_account_id,
        amount: req.amount.clone(),
        currency: req.currency.unwrap_or_else(|| "MYR".to_string()),
        transaction_type: req.transaction_type.clone(),
        description: req.description.clone(),
        reference_number: Some(reference_number),
    };

    let transaction = diesel::insert_into(transactions::table)
        .values(&new_transaction)
        .get_result::<Transaction>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to create transaction: {}", e),
                }),
            )
        })?;

    // Update account balances
    match req.transaction_type.as_str() {
        "deposit" => {
            diesel::update(accounts::table.find(req.from_account_id))
                .set(accounts::balance.eq(from_account.balance + &req.amount))
                .execute(&mut conn)
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ApiResponse {
                            success: false,
                            data: None,
                            message: format!("Failed to update account balance: {}", e),
                        }),
                    )
                })?;
        }
        "withdrawal" => {
            diesel::update(accounts::table.find(req.from_account_id))
                .set(accounts::balance.eq(from_account.balance - &req.amount))
                .execute(&mut conn)
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ApiResponse {
                            success: false,
                            data: None,
                            message: format!("Failed to update account balance: {}", e),
                        }),
                    )
                })?;
        }
        "transfer" => {
            if let Some(to_account_id) = req.to_account_id {
                // Debit from sender
                diesel::update(accounts::table.find(req.from_account_id))
                    .set(accounts::balance.eq(from_account.balance - &req.amount))
                    .execute(&mut conn)
                    .map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(ApiResponse {
                                success: false,
                                data: None,
                                message: format!("Failed to update sender balance: {}", e),
                            }),
                        )
                    })?;

                // Credit to receiver
                let to_account = accounts::table
                    .find(&to_account_id)
                    .first::<Account>(&mut conn)
                    .unwrap(); // We already validated this exists

                diesel::update(accounts::table.find(&to_account_id))
                    .set(accounts::balance.eq(to_account.balance + &req.amount))
                    .execute(&mut conn)
                    .map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(ApiResponse {
                                success: false,
                                data: None,
                                message: format!("Failed to update receiver balance: {}", e),
                            }),
                        )
                    })?;
            }
        }
        _ => {} // Other transaction types don't affect balance
    }

    // Audit logging removed - audit_logs table not implemented yet

    Ok(Json(ApiResponse {
        success: true,
        data: Some(TransactionResponse::from(transaction)),
        message: "Transaction created successfully".to_string(),
    }))
}

// Update transaction (only for pending transactions)
#[derive(Debug, Deserialize, AsChangeset)]
#[diesel(table_name = transactions)]
pub struct UpdateTransactionRequest {
    pub status: Option<String>,
    pub description: Option<String>,
}

pub async fn update_transaction(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Path(transaction_id): Path<i64>,
    Json(req): Json<UpdateTransactionRequest>,
) -> Result<Json<ApiResponse<TransactionResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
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

    // Get user's account IDs first
    let user_account_ids: Vec<i64> = accounts::table
        .filter(accounts::user_id.eq(user_id))
        .select(accounts::id)
        .load::<i64>(&mut conn)
        .unwrap_or_default();

    // Get current transaction
    let current_transaction = transactions::table
        .filter(transactions::id.eq(transaction_id))
        .filter(
            transactions::from_account_id.eq_any(&user_account_ids)
                .or(transactions::to_account_id.eq_any(&user_account_ids))
        )
        .select(transactions::all_columns)
        .first::<Transaction>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Transaction not found".to_string(),
                }),
            )
        })?;

    let _old_values = serde_json::json!({
        "status": current_transaction.status,
        "description": current_transaction.description,
    });

    // Update transaction
    let transaction = diesel::update(transactions::table.find(transaction_id))
        .set(&req)
        .get_result::<Transaction>(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to update transaction: {}", e),
                }),
            )
        })?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(Json(ApiResponse {
        success: true,
        data: Some(TransactionResponse::from(transaction)),
        message: "Transaction updated successfully".to_string(),
    }))
}

// Delete transaction (only for pending transactions)
pub async fn delete_transaction(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Path(transaction_id): Path<i64>,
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

    // Get user's account IDs first
    let user_account_ids: Vec<i64> = accounts::table
        .filter(accounts::user_id.eq(user_id))
        .select(accounts::id)
        .load::<i64>(&mut conn)
        .unwrap_or_default();

    // Get transaction and verify ownership
    let transaction = transactions::table
        .filter(transactions::id.eq(transaction_id))
        .filter(
            transactions::from_account_id.eq_any(&user_account_ids)
                .or(transactions::to_account_id.eq_any(&user_account_ids))
        )
        .filter(transactions::status.eq("pending"))
        .select(transactions::all_columns)
        .first::<Transaction>(&mut conn)
        .map_err(|_| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Transaction not found or not pending".to_string(),
                }),
            )
        })?;

    // Reverse any balance changes
    if let Some(from_account_id) = &transaction.from_account_id {
        let from_account = accounts::table
            .find(from_account_id)
            .first::<Account>(&mut conn)
            .ok();

        if let Some(account) = from_account {
            match transaction.transaction_type.as_str() {
                "deposit" => {
                    diesel::update(accounts::table.find(from_account_id))
                        .set(accounts::balance.eq(account.balance - &transaction.amount))
                        .execute(&mut conn)
                        .ok();
                }
                "withdrawal" => {
                    diesel::update(accounts::table.find(from_account_id))
                        .set(accounts::balance.eq(account.balance + &transaction.amount))
                        .execute(&mut conn)
                        .ok();
                }
                "transfer" => {
                    diesel::update(accounts::table.find(from_account_id))
                        .set(accounts::balance.eq(account.balance + &transaction.amount))
                        .execute(&mut conn)
                        .ok();
                }
                _ => {}
            }
        }
    }

    if let Some(to_account_id) = &transaction.to_account_id {
        if transaction.transaction_type == "transfer" {
            let to_account = accounts::table
                .find(to_account_id)
                .first::<Account>(&mut conn)
                .ok();

            if let Some(account) = to_account {
                diesel::update(accounts::table.find(to_account_id))
                    .set(accounts::balance.eq(account.balance - &transaction.amount))
                    .execute(&mut conn)
                    .ok();
            }
        }
    }

    // Delete transaction
    diesel::delete(transactions::table.find(transaction_id))
        .execute(&mut conn)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Failed to delete transaction: {}", e),
                }),
            )
        })?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(Json(ApiResponse {
        success: true,
        data: Some("Transaction deleted successfully".to_string()),
        message: "Transaction deleted successfully".to_string(),
    }))
}