// Insurance Handler - Stub
// TODO: Full implementation

use axum::{extract::{Path, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use crate::db::DbPool;

#[derive(Serialize)]
pub struct ApiResponse<T> { pub success: bool, pub data: Option<T>, pub message: String }

pub async fn get_policies(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Policies endpoint".to_string() }))
}
pub async fn get_policy(State(_pool): State<DbPool>, Path(_id): Path<i64>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn create_policy(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn update_policy(State(_pool): State<DbPool>, Path(_id): Path<i64>, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn delete_policy(State(_pool): State<DbPool>, Path(_id): Path<i64>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn get_claims(State(_pool): State<DbPool>, Path(_policy_id): Path<i64>) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Claims endpoint".to_string() }))
}
pub async fn create_claim(State(_pool): State<DbPool>, Path(_policy_id): Path<i64>, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn update_claim(State(_pool): State<DbPool>, Path(_id): Path<i64>, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
