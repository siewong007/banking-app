// Enhanced Audit Log Viewer
// Provides comprehensive audit trail with filtering, search, and analytics

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{db::DbPool, jwt::Claims, models::*, schema::*};

#[derive(Debug, Deserialize)]
pub struct AuditLogFilters {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub action: Option<String>,           // Filter by action type
    pub resource_type: Option<String>,     // Filter by resource
    pub user_id: Option<String>,          // Filter by user
    pub start_date: Option<String>,        // Filter by date range
    pub end_date: Option<String>,
    pub search: Option<String>,            // General search
}

#[derive(Debug, Serialize)]
pub struct EnhancedAuditLogResponse {
    pub data: Vec<EnhancedAuditLog>,
    pub pagination: PaginationInfo,
    pub summary: AuditSummary,
    pub filters_applied: FiltersApplied,
}

#[derive(Debug, Serialize)]
pub struct EnhancedAuditLog {
    pub id: String,
    pub action: String,
    pub action_type: ActionType,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub user: Option<UserInfo>,
    pub changes: Option<ChangesSummary>,
    pub metadata: AuditMetadata,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionType {
    Create,
    Read,
    Update,
    Delete,
    Login,
    Logout,
    Other,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub full_name: String,
}

#[derive(Debug, Serialize)]
pub struct ChangesSummary {
    pub fields_changed: Vec<String>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct AuditMetadata {
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct PaginationInfo {
    pub current_page: i64,
    pub page_size: i64,
    pub total_records: i64,
    pub total_pages: i64,
    pub has_next: bool,
    pub has_previous: bool,
}

#[derive(Debug, Serialize)]
pub struct AuditSummary {
    pub total_actions: i64,
    pub actions_by_type: HashMap<String, i64>,
    pub resources_affected: HashMap<String, i64>,
    pub unique_users: i64,
    pub date_range: DateRange,
}

#[derive(Debug, Serialize)]
pub struct DateRange {
    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct FiltersApplied {
    pub action: Option<String>,
    pub resource_type: Option<String>,
    pub user_id: Option<String>,
    pub date_range: bool,
    pub search_term: Option<String>,
}

fn classify_action(action: &str) -> ActionType {
    match action.to_lowercase().as_str() {
        s if s.contains("create") || s.contains("insert") || s.contains("register") => ActionType::Create,
        s if s.contains("read") || s.contains("view") || s.contains("get") => ActionType::Read,
        s if s.contains("update") || s.contains("edit") || s.contains("modify") => ActionType::Update,
        s if s.contains("delete") || s.contains("remove") => ActionType::Delete,
        s if s.contains("login") || s.contains("signin") => ActionType::Login,
        s if s.contains("logout") || s.contains("signout") => ActionType::Logout,
        _ => ActionType::Other,
    }
}

// Get enhanced audit logs with filtering and analytics
pub async fn get_enhanced_audit_logs(
    State(pool): State<DbPool>,
    Extension(_claims): Extension<Claims>,
    Query(filters): Query<AuditLogFilters>,
) -> Result<Json<EnhancedAuditLogResponse>, (StatusCode, String)> {
    let page = filters.page.unwrap_or(1).max(1);
    let page_size = filters.page_size.unwrap_or(50).min(200);
    let offset = (page - 1) * page_size;

    let conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Build dynamic query based on filters
    let mut query = audit_logs::table.into_boxed();
    let mut count_query = audit_logs::table.into_boxed();

    // Apply action filter
    if let Some(ref action_filter) = filters.action {
        query = query.filter(audit_logs::action.eq(action_filter));
        count_query = count_query.filter(audit_logs::action.eq(action_filter));
    }

    // Apply resource type filter
    if let Some(ref resource_filter) = filters.resource_type {
        query = query.filter(audit_logs::resource_type.eq(resource_filter));
        count_query = count_query.filter(audit_logs::resource_type.eq(resource_filter));
    }

    // Apply user ID filter
    if let Some(ref user_id_filter) = filters.user_id {
        query = query.filter(audit_logs::user_id.eq(user_id_filter));
        count_query = count_query.filter(audit_logs::user_id.eq(user_id_filter));
    }

    // Apply date range filters (simplified for now)
    let has_date_filter = filters.start_date.is_some() || filters.end_date.is_some();

    // Apply search filter
    if let Some(ref search_term) = filters.search {
        let pattern = format!("%{}%", search_term);
        let pattern_clone = pattern.clone();
        query = query.filter(
            audit_logs::action
                .like(pattern.clone())
                .or(audit_logs::resource_type.like(pattern)),
        );
        count_query = count_query.filter(
            audit_logs::action
                .like(pattern_clone.clone())
                .or(audit_logs::resource_type.like(pattern_clone)),
        );
    }

    // Get total count
    let total: i64 = count_query
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get audit logs
    let logs: Vec<AuditLog> = query
        .order(audit_logs::created_at.desc())
        .limit(page_size)
        .offset(offset)
        .load(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Enhance audit logs with user information
    let mut enhanced_logs = Vec::new();
    for log in logs {
        let user_info = if let Some(ref uid) = log.user_id {
            users::table
                .find(uid)
                .first::<User>(&mut conn)
                .ok()
                .map(|u| UserInfo {
                    id: u.id.clone(),
                    email: u.email.clone(),
                    full_name: format!("{} {}", u.first_name, u.last_name),
                })
        } else {
            None
        };

        // Extract fields changed
        let changes = if log.old_values.is_some() || log.new_values.is_some() {
            let fields_changed = if let Some(ref old) = log.old_values {
                if let Some(obj) = old.as_object() {
                    obj.keys().map(|k| k.clone()).collect()
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };

            Some(ChangesSummary {
                fields_changed,
                old_values: log.old_values.clone(),
                new_values: log.new_values.clone(),
            })
        } else {
            None
        };

        enhanced_logs.push(EnhancedAuditLog {
            id: log.id,
            action: log.action.clone(),
            action_type: classify_action(&log.action),
            resource_type: log.resource_type.clone(),
            resource_id: log.resource_id,
            user: user_info,
            changes,
            metadata: AuditMetadata {
                ip_address: log.ip_address,
                user_agent: log.user_agent,
                timestamp: log.created_at,
            },
            created_at: log.created_at,
        });
    }

    // Calculate summary statistics
    let summary = calculate_audit_summary(&conn, &filters)?;

    // Pagination info
    let total_pages = (total + page_size - 1) / page_size;
    let pagination = PaginationInfo {
        current_page: page,
        page_size,
        total_records: total,
        total_pages,
        has_next: page < total_pages,
        has_previous: page > 1,
    };

    // Filters applied
    let filters_applied = FiltersApplied {
        action: filters.action,
        resource_type: filters.resource_type,
        user_id: filters.user_id,
        date_range: has_date_filter,
        search_term: filters.search,
    };

    Ok(Json(EnhancedAuditLogResponse {
        data: enhanced_logs,
        pagination,
        summary,
        filters_applied,
    }))
}

fn calculate_audit_summary(
    conn: &PgConnection,
    filters: &AuditLogFilters,
) -> Result<AuditSummary, (StatusCode, String)> {
    // Get all audit logs matching filters (without pagination)
    let mut query = audit_logs::table.into_boxed();

    if let Some(ref action_filter) = filters.action {
        query = query.filter(audit_logs::action.eq(action_filter));
    }
    if let Some(ref resource_filter) = filters.resource_type {
        query = query.filter(audit_logs::resource_type.eq(resource_filter));
    }
    if let Some(ref user_id_filter) = filters.user_id {
        query = query.filter(audit_logs::user_id.eq(user_id_filter));
    }

    let all_logs: Vec<AuditLog> = query
        .load(conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let total_actions = all_logs.len() as i64;

    // Count actions by type
    let mut actions_by_type: HashMap<String, i64> = HashMap::new();
    for log in &all_logs {
        *actions_by_type.entry(log.action.clone()).or_insert(0) += 1;
    }

    // Count resources affected
    let mut resources_affected: HashMap<String, i64> = HashMap::new();
    for log in &all_logs {
        *resources_affected
            .entry(log.resource_type.clone())
            .or_insert(0) += 1;
    }

    // Count unique users
    let unique_users: std::collections::HashSet<String> = all_logs
        .iter()
        .filter_map(|log| log.user_id.clone())
        .collect();

    // Get date range
    let dates: Vec<DateTime<Utc>> = all_logs.iter().map(|log| log.created_at).collect();
    let date_range = DateRange {
        start: dates.iter().min().copied(),
        end: dates.iter().max().copied(),
    };

    Ok(AuditSummary {
        total_actions,
        actions_by_type,
        resources_affected,
        unique_users: unique_users.len() as i64,
        date_range,
    })
}

#[derive(Debug, Serialize)]
pub struct AuditAnalytics {
    pub timeline: Vec<TimelineEntry>,
    pub top_users: Vec<UserActivitySummary>,
    pub action_distribution: HashMap<String, i64>,
    pub resource_distribution: HashMap<String, i64>,
}

#[derive(Debug, Serialize)]
pub struct TimelineEntry {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct UserActivitySummary {
    pub user_id: String,
    pub user_email: String,
    pub action_count: i64,
}

// Get audit analytics for dashboard
pub async fn get_audit_analytics(
    State(pool): State<DbPool>,
    Extension(_claims): Extension<Claims>,
) -> Result<Json<AuditAnalytics>, (StatusCode, String)> {
    let conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get all audit logs for analytics
    let all_logs: Vec<AuditLog> = audit_logs::table
        .order(audit_logs::created_at.desc())
        .limit(1000) // Limit for performance
        .load(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Action distribution
    let mut action_distribution: HashMap<String, i64> = HashMap::new();
    for log in &all_logs {
        *action_distribution.entry(log.action.clone()).or_insert(0) += 1;
    }

    // Resource distribution
    let mut resource_distribution: HashMap<String, i64> = HashMap::new();
    for log in &all_logs {
        *resource_distribution
            .entry(log.resource_type.clone())
            .or_insert(0) += 1;
    }

    // Timeline (group by date)
    let mut timeline_map: HashMap<String, i64> = HashMap::new();
    for log in &all_logs {
        let date_str = log.created_at.format("%Y-%m-%d").to_string();
        *timeline_map.entry(date_str).or_insert(0) += 1;
    }
    let mut timeline: Vec<TimelineEntry> = timeline_map
        .into_iter()
        .map(|(date, count)| TimelineEntry { date, count })
        .collect();
    timeline.sort_by(|a, b| a.date.cmp(&b.date));

    // Top users by activity
    let mut user_activity: HashMap<String, i64> = HashMap::new();
    for log in &all_logs {
        if let Some(ref uid) = log.user_id {
            *user_activity.entry(uid.clone()).or_insert(0) += 1;
        }
    }

    let mut top_users = Vec::new();
    for (user_id, count) in user_activity.iter().take(10) {
        if let Ok(user) = users::table.find(user_id).first::<User>(&mut conn) {
            top_users.push(UserActivitySummary {
                user_id: user.id.clone(),
                user_email: user.email.clone(),
                action_count: *count,
            });
        }
    }
    top_users.sort_by(|a, b| b.action_count.cmp(&a.action_count));

    Ok(Json(AuditAnalytics {
        timeline,
        top_users,
        action_distribution,
        resource_distribution,
    }))
}
