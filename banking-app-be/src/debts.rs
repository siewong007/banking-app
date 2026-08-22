// Debt Management Handler - Stub
// TODO: Full implementation

use axum::{extract::{Path, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use crate::db::DbPool;

#[derive(Serialize)]
pub struct ApiResponse<T> { pub success: bool, pub data: Option<T>, pub message: String }

pub async fn get_debts(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Debts endpoint".to_string() }))
}
pub async fn get_debt(State(_pool): State<DbPool>, Path(_id): Path<i64>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn create_debt(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn update_debt(State(_pool): State<DbPool>, Path(_id): Path<i64>, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn delete_debt(State(_pool): State<DbPool>, Path(_id): Path<i64>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn record_payment(State(_pool): State<DbPool>, Path(_id): Path<i64>, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn get_payoff_calculator(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn get_debt_summary(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}

pub async fn make_payment(State(pool): State<DbPool>, id: Path<i64>, payload: Json<serde_json::Value>) -> impl IntoResponse {
    record_payment(State(pool), id, payload).await
}
pub async fn get_payment_history(State(_pool): State<DbPool>, Path(_id): Path<i64>) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Payment history endpoint".to_string() }))
}
pub async fn get_payoff_plan(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
