// Enhanced System Health Monitor
// Provides comprehensive system health metrics with beautiful presentation

use axum::{extract::State, http::StatusCode, response::Json, Extension};
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::SystemTime;

use crate::{db::DbPool, jwt::Claims, schema::*};

#[derive(Debug, Serialize)]
pub struct SystemHealthResponse {
    pub status: HealthStatus,
    pub timestamp: DateTime<Utc>,
    pub uptime_seconds: u64,
    pub version: String,
    pub components: Vec<ComponentHealth>,
    pub metrics: SystemMetrics,
    pub database: DatabaseMetrics,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

#[derive(Debug, Serialize)]
pub struct ComponentHealth {
    pub name: String,
    pub status: ComponentStatus,
    pub message: Option<String>,
    pub response_time_ms: Option<u64>,
    pub last_check: DateTime<Utc>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum ComponentStatus {
    Up,
    Down,
    Degraded,
}

#[derive(Debug, Serialize)]
pub struct SystemMetrics {
    pub total_users: i64,
    pub active_users: i64,
    pub verified_users: i64,
    pub total_accounts: i64,
    pub active_accounts: i64,
    pub total_transactions: i64,
    pub transactions_today: i64,
    pub transactions_last_hour: i64,
}

#[derive(Debug, Serialize)]
pub struct DatabaseMetrics {
    pub status: ComponentStatus,
    pub connection_pool_size: i32,
    pub active_connections: i32,
    pub idle_connections: i32,
    pub response_time_ms: u64,
    pub total_queries: i64,
}

// Static variable to track server start time
static mut SERVER_START_TIME: Option<SystemTime> = None;

pub fn initialize_health_monitor() {
    unsafe {
        SERVER_START_TIME = Some(SystemTime::now());
    }
}

pub fn get_uptime_seconds() -> u64 {
    unsafe {
        if let Some(start_time) = SERVER_START_TIME {
            SystemTime::now()
                .duration_since(start_time)
                .unwrap_or_default()
                .as_secs()
        } else {
            0
        }
    }
}

// Get comprehensive system health with beautiful metrics
pub async fn get_enhanced_system_health(
    State(pool): State<DbPool>,
    Extension(_claims): Extension<Claims>,
) -> Result<Json<SystemHealthResponse>, (StatusCode, String)> {
    let now = Utc::now();
    let uptime = get_uptime_seconds();

    // Database health check with timing
    let db_start = std::time::Instant::now();
    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    use diesel::connection::SimpleConnection;
    let db_status = match conn.batch_execute("SELECT 1") {
        Ok(_) => ComponentStatus::Up,
        Err(_) => ComponentStatus::Down,
    };
    let db_response_time = db_start.elapsed().as_millis() as u64;

    // Get system metrics
    let total_users: i64 = users::table
        .count()
        .get_result(&mut conn)
        .unwrap_or(0);

    let active_users: i64 = users::table
        .filter(users::is_active.eq(true))
        .count()
        .get_result(&mut conn)
        .unwrap_or(0);

    let verified_users: i64 = users::table
        .filter(users::is_verified.eq(true))
        .count()
        .get_result(&mut conn)
        .unwrap_or(0);

    let total_accounts: i64 = accounts::table
        .count()
        .get_result(&mut conn)
        .unwrap_or(0);

    let active_accounts: i64 = accounts::table
        .filter(accounts::is_active.eq(true))
        .count()
        .get_result(&mut conn)
        .unwrap_or(0);

    let total_transactions: i64 = transactions::table
        .count()
        .get_result(&mut conn)
        .unwrap_or(0);

    // Calculate transactions today
    let today_start = Utc::now().date_naive().and_hms_opt(0, 0, 0);
    let transactions_today: i64 = if let Some(start) = today_start {
        transactions::table
            .filter(transactions::created_at.ge(start))
            .count()
            .get_result(&mut conn)
            .unwrap_or(0)
    } else {
        0
    };

    // Calculate transactions in last hour
    let one_hour_ago = Utc::now() - chrono::Duration::hours(1);
    let transactions_last_hour: i64 = transactions::table
        .filter(transactions::created_at.ge(one_hour_ago.naive_utc()))
        .count()
        .get_result(&mut conn)
        .unwrap_or(0);

    // Component health checks
    let mut components = vec![
        ComponentHealth {
            name: "Database".to_string(),
            status: db_status.clone(),
            message: Some("PostgreSQL connection".to_string()),
            response_time_ms: Some(db_response_time),
            last_check: now,
        },
        ComponentHealth {
            name: "API Server".to_string(),
            status: ComponentStatus::Up,
            message: Some("REST API operational".to_string()),
            response_time_ms: None,
            last_check: now,
        },
    ];

    // Overall system status
    let overall_status = if matches!(db_status, ComponentStatus::Down) {
        HealthStatus::Unhealthy
    } else if db_response_time > 1000 {
        HealthStatus::Degraded
    } else {
        HealthStatus::Healthy
    };

    // Database metrics
    let pool_state = pool.state();
    let database_metrics = DatabaseMetrics {
        status: db_status,
        connection_pool_size: pool_state.connections as i32,
        active_connections: (pool_state.connections - pool_state.idle_connections) as i32,
        idle_connections: pool_state.idle_connections as i32,
        response_time_ms: db_response_time,
        total_queries: 0, // Would need query counter implementation
    };

    let metrics = SystemMetrics {
        total_users,
        active_users,
        verified_users,
        total_accounts,
        active_accounts,
        total_transactions,
        transactions_today,
        transactions_last_hour,
    };

    Ok(Json(SystemHealthResponse {
        status: overall_status,
        timestamp: now,
        uptime_seconds: uptime,
        version: env!("CARGO_PKG_VERSION").to_string(),
        components,
        metrics,
        database: database_metrics,
    }))
}

#[derive(Debug, Serialize)]
pub struct QuickHealthResponse {
    pub status: &'static str,
    pub timestamp: DateTime<Utc>,
}

// Simple health check endpoint
pub async fn quick_health_check() -> Json<QuickHealthResponse> {
    Json(QuickHealthResponse {
        status: "healthy",
        timestamp: Utc::now(),
    })
}
