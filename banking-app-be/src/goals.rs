// Financial Goals Handler

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::{NaiveDate, Utc};
use diesel::prelude::*;
use bigdecimal::{BigDecimal, ToPrimitive};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::db::DbPool;
use crate::finance_models::{
    FinancialGoal, NewFinancialGoal, FinancialGoalResponse,
    GoalMilestone, NewGoalMilestone,
    GoalContribution, NewGoalContribution,
    SavingsRule, NewSavingsRule,
};
use crate::schema::{financial_goals, goal_milestones, goal_contributions, savings_rules};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateGoalRequest {
    pub name: String,
    pub description: Option<String>,
    pub goal_type: Option<String>,
    pub target_amount: String,
    pub currency: Option<String>,
    pub target_date: Option<NaiveDate>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub priority: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct ContributeRequest {
    pub amount: String,
    pub notes: Option<String>,
}

// Get all goals
pub async fn get_goals(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<FinancialGoalResponse>> {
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

    let result = financial_goals::table
        .filter(financial_goals::user_id.eq(user_id))
        .order(financial_goals::priority.asc())
        .load::<FinancialGoal>(&mut conn);

    match result {
        Ok(goals) => {
            let today = Utc::now().date_naive();
            let responses: Vec<FinancialGoalResponse> = goals
                .into_iter()
                .map(|g| {
                    let progress = if g.target_amount > BigDecimal::from(0) {
                        (&g.current_amount / &g.target_amount * BigDecimal::from(100))
                            .to_f64()
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    };

                    let days_remaining = g.target_date.map(|d| (d - today).num_days());
                    let monthly_needed = if let Some(days) = days_remaining {
                        if days > 0 {
                            let remaining = &g.target_amount - &g.current_amount;
                            let months = days as f64 / 30.0;
                            if months > 0.0 {
                                Some((remaining.to_f64().unwrap_or(0.0) / months).to_string())
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    FinancialGoalResponse {
                        id: g.id,
                        user_id: g.user_id,
                        account_id: g.account_id,
                        name: g.name,
                        description: g.description,
                        goal_type: g.goal_type,
                        target_amount: g.target_amount.to_string(),
                        current_amount: g.current_amount.to_string(),
                        currency: g.currency,
                        target_date: g.target_date,
                        icon: g.icon,
                        color: g.color,
                        priority: g.priority,
                        status: g.status,
                        progress_percentage: progress,
                        days_remaining,
                        monthly_needed,
                        created_at: g.created_at,
                        updated_at: g.updated_at,
                    }
                })
                .collect();

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(responses),
                    message: "Goals retrieved successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve goals: {}", e),
            }),
        ),
    }
}

// Get goal by ID
pub async fn get_goal(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<FinancialGoal> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    match financial_goals::table.find(id).first::<FinancialGoal>(&mut conn) {
        Ok(goal) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(goal),
                message: "Goal retrieved successfully".to_string(),
            }),
        ),
        Err(diesel::NotFound) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Goal not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve goal: {}", e),
            }),
        ),
    }
}

// Create goal
pub async fn create_goal(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<CreateGoalRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<FinancialGoal> {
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

    let target_amount = match BigDecimal::from_str(&payload.target_amount) {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Invalid target amount".to_string(),
                }),
            );
        }
    };

    let new_goal = NewFinancialGoal {
        user_id,
        account_id: None,
        name: payload.name,
        description: payload.description,
        goal_type: payload.goal_type.unwrap_or_else(|| "savings".to_string()),
        target_amount,
        currency: payload.currency.unwrap_or_else(|| "USD".to_string()),
        target_date: payload.target_date,
        icon: payload.icon,
        color: payload.color,
        priority: payload.priority.unwrap_or(1),
    };

    match diesel::insert_into(financial_goals::table)
        .values(&new_goal)
        .get_result::<FinancialGoal>(&mut conn)
    {
        Ok(goal) => (
            StatusCode::CREATED,
            Json(ApiResponse {
                success: true,
                data: Some(goal),
                message: "Goal created successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to create goal: {}", e),
            }),
        ),
    }
}

// Update goal
pub async fn update_goal(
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

// Delete goal
pub async fn delete_goal(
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

    match diesel::delete(financial_goals::table.find(id)).execute(&mut conn) {
        Ok(count) if count > 0 => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Goal deleted successfully".to_string(),
            }),
        ),
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Goal not found".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to delete goal: {}", e),
            }),
        ),
    }
}

// Contribute to goal
pub async fn contribute_to_goal(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(payload): Json<ContributeRequest>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<FinancialGoal> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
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

    // Get current goal
    let goal = match financial_goals::table.find(id).first::<FinancialGoal>(&mut conn) {
        Ok(g) => g,
        Err(diesel::NotFound) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Goal not found".to_string(),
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
    };

    // Update goal amount
    let new_amount = &goal.current_amount + &amount;
    let new_status = if new_amount >= goal.target_amount {
        "completed"
    } else {
        &goal.status
    };

    match diesel::update(financial_goals::table.find(id))
        .set((
            financial_goals::current_amount.eq(&new_amount),
            financial_goals::status.eq(new_status),
        ))
        .get_result::<FinancialGoal>(&mut conn)
    {
        Ok(updated_goal) => {
            // Record contribution
            let contribution = NewGoalContribution {
                goal_id: id,
                transaction_id: None,
                savings_rule_id: None,
                amount,
                contribution_type: "manual".to_string(),
                notes: payload.notes,
            };

            let _ = diesel::insert_into(goal_contributions::table)
                .values(&contribution)
                .execute(&mut conn);

            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some(updated_goal),
                    message: "Contribution added successfully".to_string(),
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to add contribution: {}", e),
            }),
        ),
    }
}

// Get goal contributions
pub async fn get_goal_contributions(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<GoalContribution>> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    match goal_contributions::table
        .filter(goal_contributions::goal_id.eq(id))
        .order(goal_contributions::created_at.desc())
        .load::<GoalContribution>(&mut conn)
    {
        Ok(contributions) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(contributions),
                message: "Contributions retrieved successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve contributions: {}", e),
            }),
        ),
    }
}

// Get savings rules
pub async fn get_savings_rules(
    State(pool): State<DbPool>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<SavingsRule>> {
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

    match savings_rules::table
        .filter(savings_rules::user_id.eq(user_id))
        .load::<SavingsRule>(&mut conn)
    {
        Ok(rules) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(rules),
                message: "Savings rules retrieved successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve savings rules: {}", e),
            }),
        ),
    }
}

// Create savings rule
pub async fn create_savings_rule(
    State(_pool): State<DbPool>,
    headers: axum::http::HeaderMap,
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

// Update savings rule
pub async fn update_savings_rule(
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

// Delete savings rule
pub async fn delete_savings_rule(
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

    match diesel::delete(savings_rules::table.find(id)).execute(&mut conn) {
        Ok(count) if count > 0 => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: None,
                message: "Savings rule deleted".to_string(),
            }),
        ),
        Ok(_) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Savings rule not found".to_string(),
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

// Add milestone
pub async fn add_milestone(
    State(_pool): State<DbPool>,
    Path(_goal_id): Path<i64>,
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


// Get milestones for a goal
pub async fn get_goal_milestones(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<Vec<GoalMilestone>> {
                    success: false,
                    data: None,
                    message: format!("Database connection error: {}", e),
                }),
            );
        }
    };

    match goal_milestones::table
        .filter(goal_milestones::goal_id.eq(id))
        .order(goal_milestones::created_at.asc())
        .load::<GoalMilestone>(&mut conn)
    {
        Ok(milestones) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(milestones),
                message: "Milestones retrieved successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: format!("Failed to retrieve milestones: {}", e),
            }),
        ),
    }
}
