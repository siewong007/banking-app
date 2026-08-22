// Budget Management Handler

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::{Datelike, Duration, NaiveDate, Utc};
use diesel::prelude::*;
use bigdecimal::{BigDecimal, ToPrimitive};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::db::DbPool;
use crate::finance_models::{
    Budget, NewBudget, UpdateBudget, BudgetResponse,
    BudgetPeriod, NewBudgetPeriod,
    ExpenseCategory,
};
use crate::schema::{budgets, budget_periods, expense_categories, transaction_categories, transactions};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateBudgetRequest {
    pub category_id: Option<i64>,
    pub name: String,
    pub amount: String,
    pub currency: Option<String>,
    pub cycle_type: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub rollover_unused: Option<bool>,
    pub alert_threshold: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBudgetRequest {
    pub category_id: Option<i64>,
    pub name: Option<String>,
    pub amount: Option<String>,
    pub currency: Option<String>,
    pub cycle_type: Option<String>,
    pub end_date: Option<NaiveDate>,
    pub rollover_unused: Option<bool>,
    pub alert_threshold: Option<f64>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct BudgetQuery {
    pub active_only: Option<bool>,
    pub category_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BudgetSummary {
    pub total_budgeted: String,
    pub total_spent: String,
    pub total_remaining: String,
    pub budgets_over: i32,
    pub budgets_warning: i32,
    pub budgets_ok: i32,
}

// Helper function to calculate period dates
fn calculate_period_dates(cycle_type: &str, start_date: NaiveDate) -> (NaiveDate, NaiveDate) {
    let today = Utc::now().date_naive();

    match cycle_type {
        "weekly" => {
            let weeks_since = (today - start_date).num_weeks();
            let period_start = start_date + Duration::weeks(weeks_since);
            let period_end = period_start + Duration::days(6);
            (period_start, period_end)
        }
        "biweekly" => {
            let weeks_since = (today - start_date).num_weeks();
            let periods = weeks_since / 2;
            let period_start = start_date + Duration::weeks(periods * 2);
            let period_end = period_start + Duration::days(13);
            (period_start, period_end)
        }
        "monthly" => {
            let period_start = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap();
            let next_month = if today.month() == 12 {
                NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).unwrap()
            } else {
                NaiveDate::from_ymd_opt(today.year(), today.month() + 1, 1).unwrap()
            };
            let period_end = next_month - Duration::days(1);
            (period_start, period_end)
        }
        "quarterly" => {
            let quarter = (today.month() - 1) / 3;
            let period_start = NaiveDate::from_ymd_opt(today.year(), quarter * 3 + 1, 1).unwrap();
            let next_quarter_month = (quarter + 1) * 3 + 1;
            let (year, month) = if next_quarter_month > 12 {
                (today.year() + 1, 1)
            } else {
                (today.year(), next_quarter_month)
            };
            let period_end = NaiveDate::from_ymd_opt(year, month, 1).unwrap() - Duration::days(1);
            (period_start, period_end)
        }
        "yearly" => {
            let period_start = NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap();
            let period_end = NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap();
            (period_start, period_end)
        }
        _ => (today, today + Duration::days(30)),
    }
}

// Get all budgets for user
pub async fn get_budgets(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Query(query): Query<BudgetQuery>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<BudgetResponse>> {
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

    let mut query_builder = budgets::table
        .filter(budgets::user_id.eq(user_id))
        .into_boxed();

    if query.active_only.unwrap_or(true) {
        query_builder = query_builder.filter(budgets::is_active.eq(true));
    }

    if let Some(cat_id) = query.category_id {
        query_builder = query_builder.filter(budgets::category_id.eq(cat_id));
    }

    let result = query_builder
        .order(budgets::name.asc())
        .load::<Budget>(&mut conn);

    match result {
        Ok(budget_list) => {
            let mut responses: Vec<BudgetResponse> = Vec::new();

            for budget in budget_list {
                // Get category name if category_id exists
                let category_name = if let Some(cat_id) = budget.category_id {
                    expense_categories::table
                        .find(cat_id)
                        .first::<ExpenseCategory>(&mut conn)
                        .ok()
                        .map(|c| c.name)
                } else {
                    None
                };

                // Calculate spent amount for current period
                let (period_start, period_end) = calculate_period_dates(&budget.cycle_type, budget.start_date);

                let spent: BigDecimal = if let Some(cat_id) = budget.category_id {
                    transaction_categories::table
                        .inner_join(transactions::table)
                        .filter(transaction_categories::category_id.eq(cat_id))
                        .filter(transactions::created_at.ge(period_start.and_hms_opt(0, 0, 0).unwrap().and_utc()))
                        .filter(transactions::created_at.le(period_end.and_hms_opt(23, 59, 59).unwrap().and_utc()))
                        .select(diesel::dsl::sum(transaction_categories::amount))
                        .first::<Option<BigDecimal>>(&mut conn)
                        .unwrap_or(None)
                        .unwrap_or(BigDecimal::from(0))
                } else {
                    BigDecimal::from(0)
                };

                let remaining = &budget.amount - &spent;
                let percentage_used = if budget.amount > BigDecimal::from(0) {
                    (&spent / &budget.amount * BigDecimal::from(100)).to_f64().unwrap_or(0.0)
                } else {
                    0.0
                };

                responses.push(BudgetResponse {
                    id: budget.id,
                    user_id: budget.user_id,
                    category_id: budget.category_id,
                    category_name,
                    name: budget.name,
                    amount: budget.amount.to_string(),
                    currency: budget.currency,
                    cycle_type: budget.cycle_type,
                    start_date: budget.start_date,
                    end_date: budget.end_date,
                    rollover_unused: budget.rollover_unused,
                    alert_threshold: budget.alert_threshold.to_string(),
                    is_active: budget.is_active,
                    spent: spent.to_string(),
                    remaining: remaining.to_string(),
                    percentage_used,
                    created_at: budget.created_at,
                    updated_at: budget.updated_at,
                });
            }

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(responses),
                    message: "Budgets retrieved successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve budgets: {}", e),
            }),
        ),
    }
}

// Get budget by ID
pub async fn get_budget(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<BudgetResponse> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    let result = budgets::table
        .find(id)
        .first::<Budget>(&mut conn);

    match result {
        Ok(budget) => {
            let category_name = if let Some(cat_id) = budget.category_id {
                expense_categories::table
                    .find(cat_id)
                    .first::<ExpenseCategory>(&mut conn)
                    .ok()
                    .map(|c| c.name)
            } else {
                None
            };

            let (period_start, period_end) = calculate_period_dates(&budget.cycle_type, budget.start_date);

            let spent: BigDecimal = if let Some(cat_id) = budget.category_id {
                transaction_categories::table
                    .inner_join(transactions::table)
                    .filter(transaction_categories::category_id.eq(cat_id))
                    .filter(transactions::created_at.ge(period_start.and_hms_opt(0, 0, 0).unwrap().and_utc()))
                    .filter(transactions::created_at.le(period_end.and_hms_opt(23, 59, 59).unwrap().and_utc()))
                    .select(diesel::dsl::sum(transaction_categories::amount))
                    .first::<Option<BigDecimal>>(&mut conn)
                    .unwrap_or(None)
                    .unwrap_or(BigDecimal::from(0))
            } else {
                BigDecimal::from(0)
            };

            let remaining = &budget.amount - &spent;
            let percentage_used = if budget.amount > BigDecimal::from(0) {
                (&spent / &budget.amount * BigDecimal::from(100)).to_f64().unwrap_or(0.0)
            } else {
                0.0
            };

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(BudgetResponse {
                        id: budget.id,
                        user_id: budget.user_id,
                        category_id: budget.category_id,
                        category_name,
                        name: budget.name,
                        amount: budget.amount.to_string(),
                        currency: budget.currency,
                        cycle_type: budget.cycle_type,
                        start_date: budget.start_date,
                        end_date: budget.end_date,
                        rollover_unused: budget.rollover_unused,
                        alert_threshold: budget.alert_threshold.to_string(),
                        is_active: budget.is_active,
                        spent: spent.to_string(),
                        remaining: remaining.to_string(),
                        percentage_used,
                        created_at: budget.created_at,
                        updated_at: budget.updated_at,
                    }),
                    message: "Budget retrieved successfully".to_string(),
                }),
            )
        }
        Err(diesel::NotFound) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Budget not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve budget: {}", e),
            }),
        ),
    }
}

// Create a new budget
pub async fn create_budget(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<CreateBudgetRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<BudgetResponse> {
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

    // Validate cycle_type
    let valid_cycles = ["weekly", "biweekly", "monthly", "quarterly", "yearly"];
    if !valid_cycles.contains(&payload.cycle_type.as_str()) {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Invalid cycle type. Must be: weekly, biweekly, monthly, quarterly, or yearly".to_string(),
            }),
        );
    }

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

    let alert_threshold = BigDecimal::from_str(
        &payload.alert_threshold.unwrap_or(80.0).to_string()
    ).unwrap_or(BigDecimal::from(80));

    let new_budget = NewBudget {
        user_id,
        category_id: payload.category_id,
        name: payload.name,
        amount,
        currency: payload.currency.unwrap_or_else(|| "USD".to_string()),
        cycle_type: payload.cycle_type,
        start_date: payload.start_date,
        end_date: payload.end_date,
        rollover_unused: payload.rollover_unused.unwrap_or(false),
        alert_threshold,
    };

    let result = diesel::insert_into(budgets::table)
        .values(&new_budget)
        .get_result::<Budget>(&mut conn);

    match result {
        Ok(budget) => {
            let category_name = if let Some(cat_id) = budget.category_id {
                expense_categories::table
                    .find(cat_id)
                    .first::<ExpenseCategory>(&mut conn)
                    .ok()
                    .map(|c| c.name)
            } else {
                None
            };

            (
                StatusCode::CREATED,
                Json(ApiResponse {
                    success: true,
                    data: Some(BudgetResponse {
                        id: budget.id,
                        user_id: budget.user_id,
                        category_id: budget.category_id,
                        category_name,
                        name: budget.name,
                        amount: budget.amount.to_string(),
                        currency: budget.currency,
                        cycle_type: budget.cycle_type,
                        start_date: budget.start_date,
                        end_date: budget.end_date,
                        rollover_unused: budget.rollover_unused,
                        alert_threshold: budget.alert_threshold.to_string(),
                        is_active: budget.is_active,
                        spent: "0".to_string(),
                        remaining: budget.amount.to_string(),
                        percentage_used: 0.0,
                        created_at: budget.created_at,
                        updated_at: budget.updated_at,
                    }),
                    message: "Budget created successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to create budget: {}", e),
            }),
        ),
    }
}

// Update a budget
pub async fn update_budget(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateBudgetRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<BudgetResponse> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    // Check if budget exists
    let existing = budgets::table.find(id).first::<Budget>(&mut conn);
    if existing.is_err() {
        return (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Budget not found".to_string(),
            }),
        );
    }

    let amount = payload.amount.as_ref().and_then(|a| BigDecimal::from_str(a).ok());
    let alert_threshold = payload.alert_threshold.and_then(|t| BigDecimal::from_str(&t.to_string()).ok());

    let update = UpdateBudget {
        category_id: payload.category_id,
        name: payload.name,
        amount,
        currency: payload.currency,
        cycle_type: payload.cycle_type,
        end_date: payload.end_date,
        rollover_unused: payload.rollover_unused,
        alert_threshold,
        is_active: payload.is_active,
    };

    let result = diesel::update(budgets::table.find(id))
        .set(&update)
        .get_result::<Budget>(&mut conn);

    match result {
        Ok(budget) => {
            let category_name = if let Some(cat_id) = budget.category_id {
                expense_categories::table
                    .find(cat_id)
                    .first::<ExpenseCategory>(&mut conn)
                    .ok()
                    .map(|c| c.name)
            } else {
                None
            };

            let (period_start, period_end) = calculate_period_dates(&budget.cycle_type, budget.start_date);

            let spent: BigDecimal = if let Some(cat_id) = budget.category_id {
                transaction_categories::table
                    .inner_join(transactions::table)
                    .filter(transaction_categories::category_id.eq(cat_id))
                    .filter(transactions::created_at.ge(period_start.and_hms_opt(0, 0, 0).unwrap().and_utc()))
                    .filter(transactions::created_at.le(period_end.and_hms_opt(23, 59, 59).unwrap().and_utc()))
                    .select(diesel::dsl::sum(transaction_categories::amount))
                    .first::<Option<BigDecimal>>(&mut conn)
                    .unwrap_or(None)
                    .unwrap_or(BigDecimal::from(0))
            } else {
                BigDecimal::from(0)
            };

            let remaining = &budget.amount - &spent;
            let percentage_used = if budget.amount > BigDecimal::from(0) {
                (&spent / &budget.amount * BigDecimal::from(100)).to_f64().unwrap_or(0.0)
            } else {
                0.0
            };

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(BudgetResponse {
                        id: budget.id,
                        user_id: budget.user_id,
                        category_id: budget.category_id,
                        category_name,
                        name: budget.name,
                        amount: budget.amount.to_string(),
                        currency: budget.currency,
                        cycle_type: budget.cycle_type,
                        start_date: budget.start_date,
                        end_date: budget.end_date,
                        rollover_unused: budget.rollover_unused,
                        alert_threshold: budget.alert_threshold.to_string(),
                        is_active: budget.is_active,
                        spent: spent.to_string(),
                        remaining: remaining.to_string(),
                        percentage_used,
                        created_at: budget.created_at,
                        updated_at: budget.updated_at,
                    }),
                    message: "Budget updated successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to update budget: {}", e),
            }),
        ),
    }
}

// Delete a budget
pub async fn delete_budget(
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

    let result = diesel::delete(budgets::table.find(id))
        .execute(&mut conn);

    match result {
        Ok(count) if count > 0 => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Budget deleted successfully".to_string(),
            }),
        ),
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Budget not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete budget: {}", e),
            }),
        ),
    }
}

// Get budget summary
pub async fn get_budget_summary(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<BudgetSummary> {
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

    let budget_list = budgets::table
        .filter(budgets::user_id.eq(user_id))
        .filter(budgets::is_active.eq(true))
        .load::<Budget>(&mut conn);

    match budget_list {
        Ok(budget_vec) => {
            let mut total_budgeted = BigDecimal::from(0);
            let mut total_spent = BigDecimal::from(0);
            let mut budgets_over = 0;
            let mut budgets_warning = 0;
            let mut budgets_ok = 0;

            for budget in &budget_vec {
                total_budgeted = total_budgeted + &budget.amount;

                let (period_start, period_end) = calculate_period_dates(&budget.cycle_type, budget.start_date);

                let spent: BigDecimal = if let Some(cat_id) = budget.category_id {
                    transaction_categories::table
                        .inner_join(transactions::table)
                        .filter(transaction_categories::category_id.eq(cat_id))
                        .filter(transactions::created_at.ge(period_start.and_hms_opt(0, 0, 0).unwrap().and_utc()))
                        .filter(transactions::created_at.le(period_end.and_hms_opt(23, 59, 59).unwrap().and_utc()))
                        .select(diesel::dsl::sum(transaction_categories::amount))
                        .first::<Option<BigDecimal>>(&mut conn)
                        .unwrap_or(None)
                        .unwrap_or(BigDecimal::from(0))
                } else {
                    BigDecimal::from(0)
                };

                total_spent = total_spent + &spent;

                let percentage = if budget.amount > BigDecimal::from(0) {
                    (&spent / &budget.amount * BigDecimal::from(100)).to_f64().unwrap_or(0.0)
                } else {
                    0.0
                };

                let threshold = budget.alert_threshold.to_f64().unwrap_or(80.0);

                if percentage >= 100.0 {
                    budgets_over += 1;
                } else if percentage >= threshold {
                    budgets_warning += 1;
                } else {
                    budgets_ok += 1;
                }
            }

            let total_remaining = &total_budgeted - &total_spent;

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(BudgetSummary {
                        total_budgeted: total_budgeted.to_string(),
                        total_spent: total_spent.to_string(),
                        total_remaining: total_remaining.to_string(),
                        budgets_over,
                        budgets_warning,
                        budgets_ok,
                    }),
                    message: "Budget summary retrieved successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve budget summary: {}", e),
            }),
        ),
    }
}


// Get periods for a budget
pub async fn get_budget_periods(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<BudgetPeriod>> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    match budget_periods::table
        .filter(budget_periods::budget_id.eq(id))
        .order(budget_periods::period_start.desc())
        .load::<BudgetPeriod>(&mut conn)
    {
        Ok(periods) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(periods),
                message: "Budget periods retrieved successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve budget periods: {}", e),
            }),
        ),
    }
}

// Get spending breakdown for a budget
pub async fn get_budget_spending(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<serde_json::Value> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    match budget_periods::table
        .filter(budget_periods::budget_id.eq(id))
        .order(budget_periods::period_start.desc())
        .load::<BudgetPeriod>(&mut conn)
    {
        Ok(periods) => {
            let total_budgeted: BigDecimal = periods.iter().map(|p| p.budgeted_amount.clone()).sum();
            let total_actual: BigDecimal = periods.iter().map(|p| p.actual_amount.clone()).sum();
            let total_rollover: BigDecimal = periods.iter().map(|p| p.rollover_amount.clone()).sum();
            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(serde_json::json!({
                        "total_budgeted": total_budgeted.to_string(),
                        "total_actual": total_actual.to_string(),
                        "total_rollover": total_rollover.to_string(),
                        "remaining": (total_budgeted - total_actual).to_string(),
                        "periods_count": periods.len(),
                    })),
                    message: "Budget spending retrieved successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve budget spending: {}", e),
            }),
        ),
    }
}
