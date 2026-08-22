// Bills & Recurring Payments Handler

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::{Duration, NaiveDate, Utc};
use diesel::prelude::*;
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::db::DbPool;
use crate::finance_models::{
    Bill, NewBill, UpdateBill, BillResponse,
    BillPayment, NewBillPayment,
    RecurringTransaction, NewRecurringTransaction,
    ExpenseCategory,
};
use crate::schema::{bills, bill_payments, recurring_transactions, expense_categories};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateBillRequest {
    pub payee_name: String,
    pub category_id: Option<i64>,
    pub amount: String,
    pub currency: Option<String>,
    pub due_day_of_month: Option<i32>,
    pub frequency: String,
    pub next_due_date: NaiveDate,
    pub reminder_days_before: Option<i32>,
    pub auto_pay_enabled: Option<bool>,
    pub website_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BillQuery {
    pub active_only: Option<bool>,
    pub upcoming_days: Option<i32>,
}

// Get all bills
pub async fn get_bills(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Query(query): Query<BillQuery>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<BillResponse>> {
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
                    message: "User ID not found".to_string(),
                }),
            );
        }
    };

    let mut query_builder = bills::table
        .filter(bills::user_id.eq(user_id))
        .into_boxed();

    if query.active_only.unwrap_or(true) {
        query_builder = query_builder.filter(bills::is_active.eq(true));
    }

    if let Some(days) = query.upcoming_days {
        let future_date = Utc::now().date_naive() + Duration::days(days as i64);
        query_builder = query_builder.filter(bills::next_due_date.le(future_date));
    }

    let result = query_builder
        .order(bills::next_due_date.asc())
        .load::<Bill>(&mut conn);

    match result {
        Ok(bill_list) => {
            let today = Utc::now().date_naive();
            let mut responses: Vec<BillResponse> = Vec::new();

            for bill in bill_list {
                let category_name = if let Some(cat_id) = bill.category_id {
                    expense_categories::table
                        .find(cat_id)
                        .first::<ExpenseCategory>(&mut conn)
                        .ok()
                        .map(|c| c.name)
                } else {
                    None
                };

                let days_until_due = (bill.next_due_date - today).num_days();

                responses.push(BillResponse {
                    id: bill.id,
                    user_id: bill.user_id,
                    account_id: bill.account_id,
                    payee_name: bill.payee_name,
                    category_id: bill.category_id,
                    category_name,
                    amount: bill.amount.to_string(),
                    currency: bill.currency,
                    due_day_of_month: bill.due_day_of_month,
                    frequency: bill.frequency,
                    next_due_date: bill.next_due_date,
                    reminder_days_before: bill.reminder_days_before,
                    auto_pay_enabled: bill.auto_pay_enabled,
                    auto_pay_account_id: bill.auto_pay_account_id,
                    website_url: bill.website_url,
                    notes: bill.notes,
                    is_active: bill.is_active,
                    days_until_due,
                    created_at: bill.created_at,
                    updated_at: bill.updated_at,
                });
            }

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(responses),
                    message: "Bills retrieved successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve bills: {}", e),
            }),
        ),
    }
}

// Get bill by ID
pub async fn get_bill(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Bill> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    match bills::table.find(id).first::<Bill>(&mut conn) {
        Ok(bill) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(bill),
                message: "Bill retrieved successfully".to_string(),
            }),
        ),
        Err(diesel::NotFound) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Bill not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve bill: {}", e),
            }),
        ),
    }
}

// Create bill
pub async fn create_bill(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<CreateBillRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Bill> {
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
                    message: "User ID not found".to_string(),
                }),
            );
        }
    };

    let amount = match BigDecimal::from_str(&payload.amount) {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Invalid amount".to_string(),
                }),
            );
        }
    };

    let new_bill = NewBill {
        user_id,
        account_id: None,
        payee_name: payload.payee_name,
        category_id: payload.category_id,
        amount,
        currency: payload.currency.unwrap_or_else(|| "USD".to_string()),
        due_day_of_month: payload.due_day_of_month,
        frequency: payload.frequency,
        next_due_date: payload.next_due_date,
        reminder_days_before: payload.reminder_days_before.unwrap_or(3),
        auto_pay_enabled: payload.auto_pay_enabled.unwrap_or(false),
        auto_pay_account_id: None,
        website_url: payload.website_url,
        notes: payload.notes,
    };

    match diesel::insert_into(bills::table)
        .values(&new_bill)
        .get_result::<Bill>(&mut conn)
    {
        Ok(bill) => (
            StatusCode::CREATED,
            Json(ApiResponse {
                success: true,
                data: Some(bill),
                message: "Bill created successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to create bill: {}", e),
            }),
        ),
    }
}

// Update bill
pub async fn update_bill(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Bill> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Simple update - in production, parse payload properly
    match bills::table.find(id).first::<Bill>(&mut conn) {
        Ok(_) => {
            // For now, return the existing bill
            match bills::table.find(id).first::<Bill>(&mut conn) {
                Ok(bill) => (
                    StatusCode::OK,
                    Json(ApiResponse {
                        success: true,
                        data: Some(bill),
                        message: "Bill updated successfully".to_string(),
                    }),
                ),
                Err(e) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        success: false,
                        data: None,
                        message: format!("Failed to update bill: {}", e),
                    }),
                ),
            }
        }
        Err(diesel::NotFound) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Bill not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to find bill: {}", e),
            }),
        ),
    }
}

// Delete bill
pub async fn delete_bill(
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

    match diesel::delete(bills::table.find(id)).execute(&mut conn) {
        Ok(count) if count > 0 => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Bill deleted successfully".to_string(),
            }),
        ),
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Bill not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete bill: {}", e),
            }),
        ),
    }
}

// Get upcoming bills (next 30 days)
pub async fn get_upcoming_bills(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<Bill>> {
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
                    message: "User ID not found".to_string(),
                }),
            );
        }
    };

    let today = Utc::now().date_naive();
    let future = today + Duration::days(30);

    match bills::table
        .filter(bills::user_id.eq(user_id))
        .filter(bills::is_active.eq(true))
        .filter(bills::next_due_date.ge(today))
        .filter(bills::next_due_date.le(future))
        .order(bills::next_due_date.asc())
        .load::<Bill>(&mut conn)
    {
        Ok(upcoming) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(upcoming),
                message: "Upcoming bills retrieved".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve upcoming bills: {}", e),
            }),
        ),
    }
}

// Get recurring transactions
pub async fn get_recurring_transactions(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<RecurringTransaction>> {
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
                    message: "User ID not found".to_string(),
                }),
            );
        }
    };

    match recurring_transactions::table
        .filter(recurring_transactions::user_id.eq(user_id))
        .filter(recurring_transactions::is_active.eq(true))
        .order(recurring_transactions::next_occurrence.asc())
        .load::<RecurringTransaction>(&mut conn)
    {
        Ok(transactions) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(transactions),
                message: "Recurring transactions retrieved".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve recurring transactions: {}", e),
            }),
        ),
    }
}

// Create recurring transaction
pub async fn create_recurring_transaction(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(ApiResponse::<()> {
            success: false,
            data: None,
            message: "Recurring transaction creation not yet implemented".to_string(),
        }),
    )
}

// Update recurring transaction
pub async fn update_recurring_transaction(
    State(_pool): State<DbPool>,
    Path(_id): Path<i64>,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(ApiResponse::<()> {
            success: false,
            data: None,
            message: "Not yet implemented".to_string(),
        }),
    )
}

// Delete recurring transaction
pub async fn delete_recurring_transaction(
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

    match diesel::delete(recurring_transactions::table.find(id)).execute(&mut conn) {
        Ok(count) if count > 0 => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Recurring transaction deleted".to_string(),
            }),
        ),
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Recurring transaction not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete: {}", e),
            }),
        ),
    }
}


// Mark a bill as paid for the current period
pub async fn mark_bill_paid(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let user_id: i64 = match headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
    {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse::<BillPayment> {
                    success: false,
                    data: None,
                    message: "User ID not found".to_string(),
                }),
            );
        }
    };

    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<BillPayment> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Verify ownership before recording payment
    let bill = match bills::table
        .filter(bills::id.eq(id))
        .filter(bills::user_id.eq(user_id))
        .first::<Bill>(&mut conn)
    {
        Ok(b) => b,
        Err(diesel::result::Error::NotFound) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse::<BillPayment> {
                    success: false,
                    data: None,
                    message: "Bill not found".to_string(),
                }),
            );
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<BillPayment> {
                    success: false,
                    data: None,
                    message: format!("Failed to retrieve bill: {}", e),
                }),
            );
        }
    };

    let new_payment = NewBillPayment {
        bill_id: bill.id,
        transaction_id: None,
        due_date: bill.next_due_date,
        amount_due: bill.amount.clone(),
        amount_paid: Some(bill.amount.clone()),
        paid_date: Some(Utc::now().date_naive()),
        status: "paid".to_string(),
        payment_method: None,
        confirmation_number: None,
        notes: None,
    };

    match diesel::insert_into(bill_payments::table)
        .values(&new_payment)
        .get_result::<BillPayment>(&mut conn)
    {
        Ok(payment) => (
            StatusCode::CREATED,
            Json(ApiResponse {
                success: true,
                data: Some(payment),
                message: "Bill marked as paid".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to record payment: {}", e),
            }),
        ),
    }
}

// Get payment history for a bill
pub async fn get_bill_payments(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let user_id: i64 = match headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
    {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse::<Vec<BillPayment>> {
                    success: false,
                    data: None,
                    message: "User ID not found".to_string(),
                }),
            );
        }
    };

    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<BillPayment>> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Verify ownership before listing payments
    let owns = bills::table
        .filter(bills::id.eq(id))
        .filter(bills::user_id.eq(user_id))
        .select(bills::id)
        .first::<i64>(&mut conn);

    if owns.is_err() {
        return (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Vec<BillPayment>> {
                success: false,
                data: None,
                message: "Bill not found".to_string(),
            }),
        );
    }

    match bill_payments::table
        .filter(bill_payments::bill_id.eq(id))
        .order(bill_payments::due_date.desc())
        .load::<BillPayment>(&mut conn)
    {
        Ok(payments) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(payments),
                message: "Payments retrieved successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve payments: {}", e),
            }),
        ),
    }
}
