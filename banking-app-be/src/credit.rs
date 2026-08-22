// Credit Score Handler - Stub
// TODO: Full implementation

use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use crate::db::DbPool;

#[derive(Serialize)]
pub struct ApiResponse<T> { pub success: bool, pub data: Option<T>, pub message: String }

pub async fn get_credit_score(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<serde_json::Value> { success: true, data: Some(serde_json::json!({"score": null, "provider": null})), message: "Credit score endpoint".to_string() }))
}
pub async fn get_credit_history(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Credit history endpoint".to_string() }))
}
pub async fn add_credit_score(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap, Json(_p): Json<serde_json::Value>) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
pub async fn get_credit_factors(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::<Vec<()>> { success: true, data: Some(vec![]), message: "Credit factors endpoint".to_string() }))
}

pub async fn get_score_history(State(pool): State<DbPool>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    get_credit_history(State(pool), headers).await
}
pub async fn get_score_factors(State(pool): State<DbPool>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    get_credit_factors(State(pool), headers).await
}
pub async fn refresh_score(State(_pool): State<DbPool>, _headers: axum::http::HeaderMap) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, Json(ApiResponse::<()> { success: false, data: None, message: "Not implemented".to_string() }))
}
