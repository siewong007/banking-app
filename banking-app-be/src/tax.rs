// Tax Planning Handler - Stub
// TODO: Full implementation

use axum::{extract::{Path, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use crate::db::DbPool;

#[derive(Serialize)]
pub struct ApiResponse<T> { pub success: bool, pub data: Option<T>, pub message: String }

pub async fn get_tax_categories(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Tax categories endpoint".to_string() }))
}
pub async fn create_tax_category(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn get_deductions(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Deductions endpoint".to_string() }))
}
pub async fn create_deduction(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn update_deduction(State(_pool): State<DbPool>, Path(_id): Path<i64>, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn delete_deduction(State(_pool): State<DbPool>, Path(_id): Path<i64>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn get_tax_summary(State(_pool): State<DbPool>, Path(_year): Path<i32>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<serde_json::Value> { success: true, data: Some(serde_json::json!({"total_income": "0", "total_deductions": "0"})), message: "Tax summary".to_string() }))
}
pub async fn get_tax_estimate(State(_pool): State<DbPool>, Path(_year): Path<i32>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}

pub async fn add_deduction(State(pool): State<DbPool>, headers: axum::http::HeaderMap, payload: Json<serde_json::Value>) -> impl IntoResponse {
    create_deduction(State(pool), headers, payload).await
}
