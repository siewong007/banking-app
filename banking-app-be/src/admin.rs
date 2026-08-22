// Admin routes for user management and RBAC

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{
    auth_middleware::AuthUser,
    db::DbPool,
    jwt::Claims,
    models::*,
    schema::{accounts, permissions, role_permissions, roles, transactions, user_roles, users},
};

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub search: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

#[derive(Debug, Deserialize)]
pub struct AssignRoleRequest {
    pub user_id: i64,
    pub role_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct RemoveRoleRequest {
    pub user_id: i64,
    pub role_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: Option<bool>,
    pub is_verified: Option<bool>,
}

// Helper function to check if user has permission
pub async fn check_permission(
    pool: &DbPool,
    user_id: i64,
    required_permission: &str,
) -> Result<bool, String> {
    let mut conn = pool.get().map_err(|e| e.to_string())?;

    // Get user's roles
    let user_role_records: Vec<UserRole> = user_roles::table
        .filter(user_roles::user_id.eq(user_id))
        .load(&mut conn)
        .map_err(|e| e.to_string())?;

    if user_role_records.is_empty() {
        return Ok(false);
    }

    let role_ids: Vec<i64> = user_role_records.iter().map(|ur| ur.role_id).collect();

    // Get permissions for these roles
    let perms: Vec<Permission> = permissions::table
        .inner_join(role_permissions::table.on(permissions::id.eq(role_permissions::permission_id)))
        .filter(role_permissions::role_id.eq_any(&role_ids))
        .select(permissions::all_columns)
        .load(&mut conn)
        .map_err(|e| e.to_string())?;

    // Check if user has the required permission
    Ok(perms.iter().any(|p| p.name == required_permission))
}

// Get all users with pagination
pub async fn get_users(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<UserWithRoles>>, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "users.read")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: users.read required".to_string(),
        ));
    }

    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).min(100);
    let offset = (page - 1) * page_size;

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Build query with search filter
    let search_pattern = params.search.as_ref().map(|s| format!("%{}%", s));

    let mut query = users::table.into_boxed();
    if let Some(ref pattern) = search_pattern {
        query = query.filter(
            users::email
                .like(pattern)
                .or(users::first_name.like(pattern))
                .or(users::last_name.like(pattern)),
        );
    }

    // Get total count (build separate query)
    let mut count_query = users::table.into_boxed();
    if let Some(ref pattern) = search_pattern {
        count_query = count_query.filter(
            users::email
                .like(pattern)
                .or(users::first_name.like(pattern))
                .or(users::last_name.like(pattern)),
        );
    }

    let total: i64 = count_query
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get users
    let users_list: Vec<User> = query
        .order(users::created_at.desc())
        .limit(page_size)
        .offset(offset)
        .load(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get roles and permissions for each user
    let mut users_with_roles = Vec::new();
    for user in users_list {
        let user_role_records: Vec<UserRole> = user_roles::table
            .filter(user_roles::user_id.eq(&user.id))
            .load(&mut conn)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let role_ids: Vec<i64> = user_role_records.iter().map(|ur| ur.role_id).collect();

        let roles_list: Vec<Role> = roles::table
            .filter(roles::id.eq_any(&role_ids))
            .load(&mut conn)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let perms: Vec<Permission> = if !role_ids.is_empty() {
            permissions::table
                .inner_join(role_permissions::table.on(permissions::id.eq(role_permissions::permission_id)))
                .filter(role_permissions::role_id.eq_any(&role_ids))
                .select(permissions::all_columns)
                .distinct()
                .load(&mut conn)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        } else {
            Vec::new()
        };

        users_with_roles.push(UserWithRoles {
            user,
            roles: roles_list,
            permissions: perms,
        });
    }

    let total_pages = (total + page_size - 1) / page_size;

    Ok(Json(PaginatedResponse {
        data: users_with_roles,
        total,
        page,
        page_size,
        total_pages,
    }))
}

// Get single user with roles
pub async fn get_user_by_id(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
    Path(user_id): Path<i64>,
) -> Result<Json<UserWithRoles>, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "users.read")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: users.read required".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let user: User = users::table
        .find(&user_id)
        .first(&mut conn)
        .map_err(|_| (StatusCode::NOT_FOUND, "User not found".to_string()))?;

    let user_role_records: Vec<UserRole> = user_roles::table
        .filter(user_roles::user_id.eq(&user.id))
        .load(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let role_ids: Vec<i64> = user_role_records.iter().map(|ur| ur.role_id).collect();

    let roles_list: Vec<Role> = roles::table
        .filter(roles::id.eq_any(&role_ids))
        .load(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let perms: Vec<Permission> = if !role_ids.is_empty() {
        permissions::table
            .inner_join(role_permissions::table.on(permissions::id.eq(role_permissions::permission_id)))
            .filter(role_permissions::role_id.eq_any(&role_ids))
            .select(permissions::all_columns)
            .distinct()
            .load(&mut conn)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    } else {
        Vec::new()
    };

    Ok(Json(UserWithRoles {
        user,
        roles: roles_list,
        permissions: perms,
    }))
}

// Update user
pub async fn update_user(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
    Path(user_id): Path<i64>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<User>, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "users.update")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: users.update required".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get old values for audit log
    let old_user: User = users::table
        .find(&user_id)
        .first(&mut conn)
        .map_err(|e| (StatusCode::NOT_FOUND, format!("User not found: {}", e)))?;

    let old_values = serde_json::json!({
        "first_name": old_user.first_name,
        "last_name": old_user.last_name,
        "phone": old_user.phone,
        "address": old_user.address,
        "is_active": old_user.is_active,
        "is_verified": old_user.is_verified,
    });

    // Update each field if provided
    use diesel::prelude::*;

    if req.first_name.is_some() || req.last_name.is_some() || req.phone.is_some() ||
       req.address.is_some() || req.is_active.is_some() || req.is_verified.is_some() {

        if let Some(fname) = req.first_name {
            diesel::update(users::table.find(&user_id))
                .set(users::first_name.eq(fname))
                .execute(&mut conn)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }
        if let Some(lname) = req.last_name {
            diesel::update(users::table.find(&user_id))
                .set(users::last_name.eq(lname))
                .execute(&mut conn)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }
        if let Some(phone) = req.phone {
            diesel::update(users::table.find(&user_id))
                .set(users::phone.eq(phone))
                .execute(&mut conn)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }
        if let Some(address) = req.address {
            diesel::update(users::table.find(&user_id))
                .set(users::address.eq(address))
                .execute(&mut conn)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }
        if let Some(is_active) = req.is_active {
            diesel::update(users::table.find(&user_id))
                .set(users::is_active.eq(is_active))
                .execute(&mut conn)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }
        if let Some(is_verified) = req.is_verified {
            diesel::update(users::table.find(&user_id))
                .set(users::is_verified.eq(is_verified))
                .execute(&mut conn)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }
    }

    let final_user: User = users::table
        .find(&user_id)
        .first(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Create new_values for audit log
    let new_values = serde_json::json!({
        "first_name": final_user.first_name,
        "last_name": final_user.last_name,
        "phone": final_user.phone,
        "address": final_user.address,
        "is_active": final_user.is_active,
        "is_verified": final_user.is_verified,
    });

    // Audit logging removed - audit_logs table not implemented yet

    Ok(Json(final_user))
}

// Delete user
pub async fn delete_user(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
    Path(user_id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "users.delete")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: users.delete required".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get user data before deletion for audit log
    let deleted_user: User = users::table
        .find(&user_id)
        .first(&mut conn)
        .map_err(|e| (StatusCode::NOT_FOUND, format!("User not found: {}", e)))?;

    let old_values = serde_json::json!({
        "email": deleted_user.email,
        "first_name": deleted_user.first_name,
        "last_name": deleted_user.last_name,
        "phone": deleted_user.phone,
        "address": deleted_user.address,
        "is_active": deleted_user.is_active,
        "is_verified": deleted_user.is_verified,
        "role": deleted_user.role,
    });

    // Clear assigned_by references in user_roles table before deleting user
    diesel::update(user_roles::table)
        .filter(user_roles::assigned_by.eq(&user_id))
        .set(user_roles::assigned_by.eq::<Option<i64>>(None))
        .execute(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to clear role assignments: {}", e)))?;

    // Delete the user (CASCADE will handle other foreign keys)
    diesel::delete(users::table.find(&user_id))
        .execute(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to delete user: {}", e)))?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(StatusCode::NO_CONTENT)
}

// Get system statistics and metrics
pub async fn get_statistics(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<HashMap<String, serde_json::Value>>, (StatusCode, String)> {
    // Check permission - only allow users with audit_logs.read or admin roles
    if !check_permission(&pool, claims.sub, "audit_logs.read")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: audit_logs.read required to view statistics".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get user statistics
    let total_users: i64 = users::table
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let active_users: i64 = users::table
        .filter(users::is_active.eq(true))
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let verified_users: i64 = users::table
        .filter(users::is_verified.eq(true))
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get account statistics
    let total_accounts: i64 = accounts::table
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let active_accounts: i64 = accounts::table
        .filter(accounts::is_active.eq(true))
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get transaction statistics
    let total_transactions: i64 = transactions::table
        .count()
        .get_result(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get today's transaction count (simplified - count all for now)
    let todays_transactions: i64 = total_transactions;

    // Get total balance sum (this might be expensive on large datasets)
    let total_balance: Option<BigDecimal> = accounts::table
        .select(diesel::dsl::sum(accounts::balance))
        .first(&mut conn)
        .ok()
        .flatten();

    let mut stats = HashMap::new();
    stats.insert("totalUsers".to_string(), serde_json::json!(total_users));
    stats.insert("activeUsers".to_string(), serde_json::json!(active_users));
    stats.insert("verifiedUsers".to_string(), serde_json::json!(verified_users));
    stats.insert("totalAccounts".to_string(), serde_json::json!(total_accounts));
    stats.insert("activeAccounts".to_string(), serde_json::json!(active_accounts));
    stats.insert("totalTransactions".to_string(), serde_json::json!(total_transactions));
    stats.insert("todaysTransactions".to_string(), serde_json::json!(todays_transactions));
    stats.insert("totalBalance".to_string(), serde_json::json!(total_balance.map(|b| b.to_string()).unwrap_or("0".to_string())));

    Ok(Json(stats))
}

// Legacy functions removed - use enhanced endpoints from system_health and audit_viewer modules

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct RoleWithPermissionsAndCount {
    #[serde(flatten)]
    pub role: Role,
    pub permissions: Vec<Permission>,
    pub user_count: i64,
}

// Get all roles
pub async fn get_roles(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<ApiResponse<Vec<RoleWithPermissionsAndCount>>>, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "roles.read")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: roles.read required".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let roles_list: Vec<Role> = roles::table
        .order(roles::name.asc())
        .load(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut roles_with_permissions = Vec::new();
    for role in roles_list {
        let perms: Vec<Permission> = permissions::table
            .inner_join(role_permissions::table.on(permissions::id.eq(role_permissions::permission_id)))
            .filter(role_permissions::role_id.eq(&role.id))
            .select(permissions::all_columns)
            .load(&mut conn)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        // Get user count for this role
        let user_count: i64 = user_roles::table
            .filter(user_roles::role_id.eq(&role.id))
            .count()
            .get_result(&mut conn)
            .unwrap_or(0);

        roles_with_permissions.push(RoleWithPermissionsAndCount {
            role,
            permissions: perms,
            user_count,
        });
    }

    Ok(Json(ApiResponse {
        success: true,
        data: Some(roles_with_permissions),
        message: "Roles retrieved successfully".to_string(),
    }))
}

// Get all permissions
pub async fn get_permissions(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<ApiResponse<HashMap<String, Vec<Permission>>>>, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "permissions.read")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: permissions.read required".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let perms: Vec<Permission> = permissions::table
        .order((permissions::resource.asc(), permissions::action.asc()))
        .load(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Group permissions by resource
    let mut grouped: HashMap<String, Vec<Permission>> = HashMap::new();
    for perm in perms {
        grouped
            .entry(perm.resource.clone())
            .or_insert_with(Vec::new)
            .push(perm);
    }

    Ok(Json(ApiResponse {
        success: true,
        data: Some(grouped),
        message: "Permissions retrieved successfully".to_string(),
    }))
}

// Assign role to user
pub async fn assign_role(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<AssignRoleRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "users.manage_roles")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: users.manage_roles required".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get role name for audit log
    let role: Role = roles::table
        .find(&req.role_id)
        .first(&mut conn)
        .map_err(|e| (StatusCode::NOT_FOUND, format!("Role not found: {}", e)))?;

    let new_user_role = NewUserRole {
        user_id: req.user_id.clone(),
        role_id: req.role_id.clone(),
        assigned_by: Some(claims.sub.clone()),
    };

    diesel::insert_into(user_roles::table)
        .values(&new_user_role)
        .on_conflict_do_nothing()
        .execute(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(StatusCode::CREATED)
}

// Remove role from user
pub async fn remove_role(
    State(pool): State<DbPool>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<RemoveRoleRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    // Check permission
    if !check_permission(&pool, claims.sub, "users.manage_roles")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Permission denied: users.manage_roles required".to_string(),
        ));
    }

    let mut conn = pool
        .get()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Get role name for audit log before deletion
    let role: Role = roles::table
        .find(&req.role_id)
        .first(&mut conn)
        .map_err(|e| (StatusCode::NOT_FOUND, format!("Role not found: {}", e)))?;

    diesel::delete(
        user_roles::table
            .filter(user_roles::user_id.eq(&req.user_id))
            .filter(user_roles::role_id.eq(&req.role_id)),
    )
    .execute(&mut conn)
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Audit logging removed - audit_logs table not implemented yet

    Ok(StatusCode::NO_CONTENT)
}
