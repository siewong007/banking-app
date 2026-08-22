// Expense Categories Handler

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::db::DbPool;
use crate::finance_models::{
    ExpenseCategory, ExpenseCategoryResponse, NewExpenseCategory, UpdateExpenseCategory,
    TransactionCategory, NewTransactionCategory,
    MerchantMapping, NewMerchantMapping,
};
use crate::schema::{expense_categories, transaction_categories, merchant_mappings};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateCategoryRequest {
    pub name: String,
    pub parent_category_id: Option<i64>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_income: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCategoryRequest {
    pub name: Option<String>,
    pub parent_category_id: Option<i64>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub is_income: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CategorizeTransactionRequest {
    pub category_id: i64,
    pub amount: String,
    pub is_auto_categorized: bool,
    pub confidence_score: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMerchantMappingRequest {
    pub merchant_name: String,
    pub merchant_pattern: Option<String>,
    pub category_id: i64,
}

// Get all categories (system + user's custom categories)
pub async fn get_categories(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<ExpenseCategoryResponse>> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Get user_id from JWT token (simplified - in production use proper auth)
    let user_id: Option<i64> = headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok());

    let result = expense_categories::table
        .filter(
            expense_categories::is_system.eq(true)
                .or(expense_categories::user_id.eq(user_id))
        )
        .order(expense_categories::name.asc())
        .load::<ExpenseCategory>(&mut conn);

    match result {
        Ok(categories) => {
            let responses: Vec<ExpenseCategoryResponse> = categories
                .into_iter()
                .map(ExpenseCategoryResponse::from)
                .collect();
            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(responses),
                    message: "Categories retrieved successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve categories: {}", e),
            }),
        ),
    }
}

// Get category by ID
pub async fn get_category(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<ExpenseCategoryResponse> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    let result = expense_categories::table
        .find(id)
        .first::<ExpenseCategory>(&mut conn);

    match result {
        Ok(category) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(ExpenseCategoryResponse::from(category)),
                message: "Category retrieved successfully".to_string(),
            }),
        ),
        Err(diesel::NotFound) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Category not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve category: {}", e),
            }),
        ),
    }
}

// Create a custom category
pub async fn create_category(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<CreateCategoryRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<ExpenseCategoryResponse> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Get user_id from JWT token
    let user_id: i64 = match headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
    {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "User ID not found in request".to_string(),
                }),
            );
        }
    };

    let new_category = NewExpenseCategory {
        user_id: Some(user_id),
        name: payload.name,
        parent_category_id: payload.parent_category_id,
        icon: payload.icon,
        color: payload.color,
        is_system: false,
        is_income: payload.is_income,
    };

    let result = diesel::insert_into(expense_categories::table)
        .values(&new_category)
        .get_result::<ExpenseCategory>(&mut conn);

    match result {
        Ok(category) => (
            StatusCode::CREATED,
            Json(ApiResponse {
                success: true,
                data: Some(ExpenseCategoryResponse::from(category)),
                message: "Category created successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to create category: {}", e),
            }),
        ),
    }
}

// Update a category
pub async fn update_category(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateCategoryRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<ExpenseCategoryResponse> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Check if it's a system category
    let category = expense_categories::table
        .find(id)
        .first::<ExpenseCategory>(&mut conn);

    match category {
        Ok(cat) if cat.is_system => {
            return (
                StatusCode::FORBIDDEN,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Cannot modify system categories".to_string(),
                }),
            );
        }
        Err(diesel::NotFound) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Category not found".to_string(),
                }),
            );
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Database error: {}", e),
                }),
            );
        }
        _ => {}
    }

    let update = UpdateExpenseCategory {
        name: payload.name,
        parent_category_id: payload.parent_category_id,
        icon: payload.icon,
        color: payload.color,
        is_income: payload.is_income,
    };

    let result = diesel::update(expense_categories::table.find(id))
        .set(&update)
        .get_result::<ExpenseCategory>(&mut conn);

    match result {
        Ok(category) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(ExpenseCategoryResponse::from(category)),
                message: "Category updated successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to update category: {}", e),
            }),
        ),
    }
}

// Delete a category
pub async fn delete_category(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Check if it's a system category
    let category = expense_categories::table
        .find(id)
        .first::<ExpenseCategory>(&mut conn);

    match category {
        Ok(cat) if cat.is_system => {
            return (
                StatusCode::FORBIDDEN,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Cannot delete system categories".to_string(),
                }),
            );
        }
        Err(diesel::NotFound) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Category not found".to_string(),
                }),
            );
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Database error: {}", e),
                }),
            );
        }
        _ => {}
    }

    let result = diesel::delete(expense_categories::table.find(id))
        .execute(&mut conn);

    match result {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Category deleted successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete category: {}", e),
            }),
        ),
    }
}

// Categorize a transaction
pub async fn categorize_transaction(
    State(pool): State<DbPool>,
    Path(transaction_id): Path<i64>,
    Json(payload): Json<CategorizeTransactionRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    let amount = match BigDecimal::from_str(&payload.amount) {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Invalid amount format".to_string(),
                }),
            );
        }
    };

    let confidence = payload.confidence_score.map(|c| BigDecimal::from_str(&c.to_string()).ok()).flatten();

    let new_tc = NewTransactionCategory {
        transaction_id,
        category_id: payload.category_id,
        amount,
        is_auto_categorized: payload.is_auto_categorized,
        confidence_score: confidence,
    };

    let result = diesel::insert_into(transaction_categories::table)
        .values(&new_tc)
        .on_conflict((transaction_categories::transaction_id, transaction_categories::category_id))
        .do_update()
        .set((
            transaction_categories::amount.eq(&new_tc.amount),
            transaction_categories::is_auto_categorized.eq(&new_tc.is_auto_categorized),
        ))
        .execute(&mut conn);

    match result {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Transaction categorized successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to categorize transaction: {}", e),
            }),
        ),
    }
}

// Get merchant mappings
pub async fn get_merchant_mappings(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<MerchantMapping>> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    let user_id: Option<i64> = headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok());

    let result = merchant_mappings::table
        .filter(
            merchant_mappings::is_global.eq(true)
                .or(merchant_mappings::user_id.eq(user_id))
        )
        .order(merchant_mappings::merchant_name.asc())
        .load::<MerchantMapping>(&mut conn);

    match result {
        Ok(mappings) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(mappings),
                message: "Merchant mappings retrieved successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve merchant mappings: {}", e),
            }),
        ),
    }
}

// Create merchant mapping
pub async fn create_merchant_mapping(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<CreateMerchantMappingRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<MerchantMapping> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    let user_id: i64 = match headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
    {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "User ID not found in request".to_string(),
                }),
            );
        }
    };

    let new_mapping = NewMerchantMapping {
        user_id: Some(user_id),
        merchant_name: payload.merchant_name,
        merchant_pattern: payload.merchant_pattern,
        category_id: payload.category_id,
        is_global: false,
    };

    let result = diesel::insert_into(merchant_mappings::table)
        .values(&new_mapping)
        .get_result::<MerchantMapping>(&mut conn);

    match result {
        Ok(mapping) => (
            StatusCode::CREATED,
            Json(ApiResponse {
                success: true,
                data: Some(mapping),
                message: "Merchant mapping created successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to create merchant mapping: {}", e),
            }),
        ),
    }
}

// Delete merchant mapping
pub async fn delete_merchant_mapping(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Check if it's a global mapping
    let mapping = merchant_mappings::table
        .find(id)
        .first::<MerchantMapping>(&mut conn);

    match mapping {
        Ok(m) if m.is_global => {
            return (
                StatusCode::FORBIDDEN,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Cannot delete global merchant mappings".to_string(),
                }),
            );
        }
        Err(diesel::NotFound) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Merchant mapping not found".to_string(),
                }),
            );
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("Database error: {}", e),
                }),
            );
        }
        _ => {}
    }

    let result = diesel::delete(merchant_mappings::table.find(id))
        .execute(&mut conn);

    match result {
        Ok(_) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Merchant mapping deleted successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete merchant mapping: {}", e),
            }),
        ),
    }
}


// Get categories assigned to a transaction
pub async fn get_transaction_categories(
    State(pool): State<DbPool>,
    Path(transaction_id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<TransactionCategory>> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    match transaction_categories::table
        .filter(transaction_categories::transaction_id.eq(transaction_id))
        .order(transaction_categories::created_at.desc())
        .load::<TransactionCategory>(&mut conn)
    {
        Ok(cats) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(cats),
                message: "Transaction categories retrieved successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve transaction categories: {}", e),
            }),
        ),
    }
}
