// Banking System - Core Library (Everything Finance App)

#[macro_use]
extern crate diesel;

// Core Modules
pub mod accounts;
pub mod admin;
// pub mod audit_viewer; // Disabled - audit_logs table not yet implemented
pub mod auth;
pub mod auth_middleware;
pub mod db;
pub mod jwt;
pub mod mcp_client;
pub mod models;
pub mod finance_models;
pub mod schema;
pub mod stocks;
pub mod system_health;
pub mod transactions;
pub mod users;
pub mod webauthn;
pub mod websocket;

// Finance Feature Modules
pub mod categories;
pub mod budgets;
pub mod bills;
pub mod goals;
pub mod debts;
pub mod net_worth;
pub mod notifications;
pub mod subscriptions;
pub mod investments;
pub mod calendar;
pub mod tax;
pub mod credit;
pub mod insurance;
pub mod documents;
pub mod currency;
pub mod income;
pub mod financial_health;
pub mod reports;

// Re-export commonly used types
pub use axum::extract::State;
pub use serde::{Deserialize, Serialize};
pub use std::result::Result;
