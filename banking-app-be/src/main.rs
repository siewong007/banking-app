use axum::{
    extract::FromRef,
    http::{HeaderName, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Json},
    routing::{get, post, put, delete},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use serde::{Deserialize, Serialize};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use banking_system::{
    accounts, admin, /* audit_viewer, */ auth, db, stocks, system_health, transactions, users, webauthn, websocket,
    // Finance Feature Modules
    categories, budgets, bills, goals, debts, net_worth, notifications, subscriptions,
    investments, calendar, tax, credit, insurance, documents, currency, income, financial_health, reports,
};

// Combined application state
// Using FromRef allows sub-states to be extracted from AppState in handlers
#[derive(Clone)]
struct AppState {
    db_pool: db::DbPool,
    ws_state: Arc<websocket::WsState>,
}

// Enable extraction of DbPool from AppState
impl FromRef<AppState> for db::DbPool {
    fn from_ref(app_state: &AppState) -> db::DbPool {
        app_state.db_pool.clone()
    }
}

// Enable extraction of WsState from AppState
impl FromRef<AppState> for Arc<websocket::WsState> {
    fn from_ref(app_state: &AppState) -> Arc<websocket::WsState> {
        app_state.ws_state.clone()
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct HealthResponse {
    status: String,
    message: String,
    version: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    message: String,
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        message: "Banking system API is running".to_string(),
        version: "1.0.0".to_string(),
    })
}

async fn root() -> &'static str {
    "Banking System API - Welcome!"
}

async fn not_found() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(ApiResponse::<()> {
            success: false,
            data: None,
            message: "Endpoint not found".to_string(),
        }),
    )
}

#[tokio::main]
async fn main() {
    // Load .env file
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "banking_system=info,tower_http=info,axum=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    println!("🔧 Initializing database connection pool...");
    let db_pool = db::establish_connection_pool();
    println!("✓ Database pool created");

    // Run database migrations
    if let Err(e) = db::run_migrations(&db_pool) {
        eprintln!("❌ Failed to run migrations: {}", e);
        return;
    }

    // Initialize WebSocket state
    println!("🔧 Initializing WebSocket state...");
    let ws_state = Arc::new(websocket::WsState::new());
    println!("✓ WebSocket state created");

    // Start stock streaming service
    let ws_state_clone = ws_state.clone();
    tokio::spawn(async move {
        stocks::start_stock_stream(ws_state_clone).await;
    });
    println!("✓ Stock streaming service started");

    // Create combined application state
    let app_state = AppState {
        db_pool: db_pool.clone(),
        ws_state: ws_state.clone(),
    };

    // Initialize system health monitor
    system_health::initialize_health_monitor();

    // Build admin router with authentication middleware
    let admin_routes = Router::new()
        // User management
        .route("/users", get(admin::get_users))
        .route("/users/{id}", get(admin::get_user_by_id))
        .route("/users/{id}", put(admin::update_user))
        .route("/users/{id}", delete(admin::delete_user))
        // Role & Permission management
        .route("/roles", get(admin::get_roles))
        .route("/permissions", get(admin::get_permissions))
        .route("/roles/assign", post(admin::assign_role))
        .route("/roles/remove", post(admin::remove_role))
        // Statistics & Metrics
        .route("/stats", get(admin::get_statistics))
        // Enhanced System Health
        .route("/health", get(system_health::get_enhanced_system_health))
        .route("/system/health", get(system_health::get_enhanced_system_health))
        // Enhanced Audit Logs - Disabled until audit_logs table is implemented
        // .route("/audit-logs", get(audit_viewer::get_enhanced_audit_logs))
        // .route("/audit/logs", get(audit_viewer::get_enhanced_audit_logs))
        // .route("/audit/analytics", get(audit_viewer::get_audit_analytics))
        .layer(axum::middleware::from_fn(banking_system::auth_middleware::auth_middleware))
        .with_state(app_state.clone());

    // Build API router
    let api_routes = Router::new()
        // Health check
        .route("/health", get(health_check))
        // Auth routes
        .route("/auth/login", post(auth::login))
        .route("/auth/register", post(auth::register))
        .route("/auth/logout", post(auth::logout))
        // User routes
        .route("/users", get(users::get_users))
        .route("/users/{id}", get(users::get_user))
        .route("/users/profile", put(users::update_user_profile))
        // Account routes
        .route("/accounts", get(accounts::get_accounts))
        .route("/accounts", post(accounts::create_account))
        .route("/accounts/{id}", get(accounts::get_account))
        .route("/accounts/{id}", put(accounts::update_account))
        .route("/accounts/{id}", delete(accounts::delete_account))
        // Transaction routes
        .route("/transactions", get(transactions::get_transactions))
        .route("/transactions", post(transactions::create_transaction))
        .route("/transactions/{id}", get(transactions::get_transaction))
        .route("/transactions/{id}", put(transactions::update_transaction))
        .route("/transactions/{id}", delete(transactions::delete_transaction))
        // WebAuthn routes
        .route("/webauthn/register/start", post(webauthn::register_start))
        .route("/webauthn/register/finish", post(webauthn::register_finish))
        .route("/webauthn/authenticate/start", post(webauthn::authenticate_start))
        .route("/webauthn/authenticate/finish", post(webauthn::authenticate_finish))
        .route("/webauthn/passkeys", get(webauthn::list_user_passkeys))
        .route("/webauthn/passkeys/status", get(webauthn::get_passkey_status))
        .route("/webauthn/passkeys/{id}", delete(webauthn::delete_user_passkey))
        // Stock routes
        .route("/stocks/quote/{symbol}", get(stocks::get_stock_quote))
        .route("/stocks/quotes", get(stocks::get_stock_quotes))
        .route("/stocks/search", get(stocks::search_stocks))
        .route("/stocks/market-overview", get(stocks::get_market_overview))

        // ===========================================
        // FINANCE FEATURE ROUTES
        // ===========================================

        // Category routes
        .route("/categories", get(categories::get_categories))
        .route("/categories", post(categories::create_category))
        .route("/categories/{id}", get(categories::get_category))
        .route("/categories/{id}", put(categories::update_category))
        .route("/categories/{id}", delete(categories::delete_category))
        .route("/transactions/{id}/categories", post(categories::categorize_transaction))
        .route("/transactions/{id}/categories", get(categories::get_transaction_categories))
        .route("/merchant-mappings", get(categories::get_merchant_mappings))
        .route("/merchant-mappings", post(categories::create_merchant_mapping))
        .route("/merchant-mappings/{id}", delete(categories::delete_merchant_mapping))

        // Budget routes
        .route("/budgets", get(budgets::get_budgets))
        .route("/budgets", post(budgets::create_budget))
        .route("/budgets/{id}", get(budgets::get_budget))
        .route("/budgets/{id}", put(budgets::update_budget))
        .route("/budgets/{id}", delete(budgets::delete_budget))
        .route("/budgets/{id}/spending", get(budgets::get_budget_spending))
        .route("/budgets/summary", get(budgets::get_budget_summary))
        .route("/budgets/{id}/periods", get(budgets::get_budget_periods))

        // Bill routes
        .route("/bills", get(bills::get_bills))
        .route("/bills", post(bills::create_bill))
        .route("/bills/{id}", get(bills::get_bill))
        .route("/bills/{id}", put(bills::update_bill))
        .route("/bills/{id}", delete(bills::delete_bill))
        .route("/bills/{id}/pay", post(bills::mark_bill_paid))
        .route("/bills/upcoming", get(bills::get_upcoming_bills))
        .route("/bills/{id}/payments", get(bills::get_bill_payments))
        .route("/recurring-transactions", get(bills::get_recurring_transactions))
        .route("/recurring-transactions", post(bills::create_recurring_transaction))
        .route("/recurring-transactions/{id}", put(bills::update_recurring_transaction))
        .route("/recurring-transactions/{id}", delete(bills::delete_recurring_transaction))

        // Financial goals routes
        .route("/goals", get(goals::get_goals))
        .route("/goals", post(goals::create_goal))
        .route("/goals/{id}", get(goals::get_goal))
        .route("/goals/{id}", put(goals::update_goal))
        .route("/goals/{id}", delete(goals::delete_goal))
        .route("/goals/{id}/contribute", post(goals::contribute_to_goal))
        .route("/goals/{id}/contributions", get(goals::get_goal_contributions))
        .route("/goals/{id}/milestones", get(goals::get_goal_milestones))
        .route("/savings-rules", get(goals::get_savings_rules))
        .route("/savings-rules", post(goals::create_savings_rule))
        .route("/savings-rules/{id}", put(goals::update_savings_rule))
        .route("/savings-rules/{id}", delete(goals::delete_savings_rule))

        // Debt management routes
        .route("/debts", get(debts::get_debts))
        .route("/debts", post(debts::create_debt))
        .route("/debts/{id}", get(debts::get_debt))
        .route("/debts/{id}", put(debts::update_debt))
        .route("/debts/{id}", delete(debts::delete_debt))
        .route("/debts/{id}/payment", post(debts::make_payment))
        .route("/debts/{id}/payments", get(debts::get_payment_history))
        .route("/debts/payoff-plan", get(debts::get_payoff_plan))
        .route("/debts/summary", get(debts::get_debt_summary))

        // Net worth routes
        .route("/net-worth", get(net_worth::get_net_worth))
        .route("/net-worth/history", get(net_worth::get_net_worth_history))
        .route("/net-worth/snapshot", post(net_worth::create_snapshot))
        .route("/assets", get(net_worth::get_assets))
        .route("/assets", post(net_worth::create_asset))
        .route("/assets/{id}", put(net_worth::update_asset))
        .route("/assets/{id}", delete(net_worth::delete_asset))
        .route("/liabilities", get(net_worth::get_liabilities))
        .route("/liabilities", post(net_worth::create_liability))
        .route("/liabilities/{id}", put(net_worth::update_liability))
        .route("/liabilities/{id}", delete(net_worth::delete_liability))

        // Notification routes
        .route("/notifications", get(notifications::get_notifications))
        .route("/notifications/{id}/read", put(notifications::mark_read))
        .route("/notifications/read-all", put(notifications::mark_all_read))
        .route("/notifications/{id}", delete(notifications::delete_notification))
        .route("/notification-preferences", get(notifications::get_preferences))
        .route("/notification-preferences", put(notifications::update_preferences))

        // Subscription routes
        .route("/subscriptions", get(subscriptions::get_subscriptions))
        .route("/subscriptions", post(subscriptions::create_subscription))
        .route("/subscriptions/{id}", get(subscriptions::get_subscription))
        .route("/subscriptions/{id}", put(subscriptions::update_subscription))
        .route("/subscriptions/{id}", delete(subscriptions::delete_subscription))
        .route("/subscriptions/summary", get(subscriptions::get_subscription_summary))

        // Investment routes
        .route("/investments", get(investments::get_investments))
        .route("/investments", post(investments::create_investment))
        .route("/investments/{id}", get(investments::get_investment))
        .route("/investments/{id}", put(investments::update_investment))
        .route("/investments/{id}", delete(investments::delete_investment))
        .route("/investments/portfolio", get(investments::get_portfolio_summary))
        .route("/investments/allocation", get(investments::get_allocation))
        .route("/investments/allocation/targets", get(investments::get_allocation_targets))
        .route("/investments/allocation/targets", put(investments::update_allocation_targets))
        .route("/dividends", get(investments::get_dividends))
        .route("/dividends", post(investments::record_dividend))

        // Calendar routes
        .route("/calendar/events", get(calendar::get_events))
        .route("/calendar/events", post(calendar::create_event))
        .route("/calendar/events/{id}", put(calendar::update_event))
        .route("/calendar/events/{id}", delete(calendar::delete_event))
        .route("/calendar/upcoming", get(calendar::get_upcoming_events))

        // Tax routes
        .route("/tax/categories", get(tax::get_tax_categories))
        .route("/tax/categories", post(tax::create_tax_category))
        .route("/tax/deductions", get(tax::get_deductions))
        .route("/tax/deductions", post(tax::add_deduction))
        .route("/tax/deductions/{id}", delete(tax::delete_deduction))
        .route("/tax/summary/{year}", get(tax::get_tax_summary))
        .route("/tax/estimate/{year}", get(tax::get_tax_estimate))

        // Credit score routes
        .route("/credit-score", get(credit::get_credit_score))
        .route("/credit-score/history", get(credit::get_score_history))
        .route("/credit-score/factors", get(credit::get_score_factors))
        .route("/credit-score/refresh", post(credit::refresh_score))

        // Insurance routes
        .route("/insurance/policies", get(insurance::get_policies))
        .route("/insurance/policies", post(insurance::create_policy))
        .route("/insurance/policies/{id}", get(insurance::get_policy))
        .route("/insurance/policies/{id}", put(insurance::update_policy))
        .route("/insurance/policies/{id}", delete(insurance::delete_policy))
        .route("/insurance/policies/{id}/claims", get(insurance::get_claims))
        .route("/insurance/policies/{id}/claims", post(insurance::file_claim))
        .route("/insurance/summary", get(insurance::get_insurance_summary))

        // Document routes
        .route("/documents", get(documents::get_documents))
        .route("/documents/{id}", get(documents::get_document))
        .route("/documents/upload", post(documents::upload_document))
        .route("/documents/{id}/download", get(documents::download_document))
        .route("/documents/{id}", put(documents::update_document))
        .route("/documents/{id}", delete(documents::delete_document))
        .route("/documents/{id}/link", post(documents::link_document))

        // Currency routes
        .route("/exchange-rates", get(currency::get_exchange_rates))
        .route("/exchange-rates/{base}/{target}", get(currency::get_rate))
        .route("/convert", post(currency::convert))

        // Income routes
        .route("/income-sources", get(income::get_income_sources))
        .route("/income-sources", post(income::create_income_source))
        .route("/income-sources/{id}", put(income::update_income_source))
        .route("/income-sources/{id}", delete(income::delete_income_source))
        .route("/income/forecast", get(income::get_income_forecast))
        .route("/income/history", get(income::get_income_history))

        // Financial health routes
        .route("/financial-health/score", get(financial_health::get_health_score))
        .route("/financial-health/history", get(financial_health::get_health_history))
        .route("/financial-health/recommendations", get(financial_health::get_recommendations))
        .route("/financial-health/calculate", post(financial_health::calculate_score))

        // Reports routes
        .route("/reports/income-expense", get(reports::get_income_expense_report))
        .route("/reports/cash-flow", get(reports::get_cash_flow_report))
        .route("/reports/spending-trends", get(reports::get_spending_trends))
        .route("/reports/category-breakdown", get(reports::get_category_breakdown))
        .route("/reports/monthly-summary", get(reports::get_monthly_summary))
        .route("/reports/yearly-summary", get(reports::get_yearly_summary))
        .route("/reports/export", post(reports::export_report))

        // Mount admin routes
        .nest("/admin", admin_routes)
        // WebSocket route
        .route("/ws", get(websocket::websocket_handler))
        .with_state(app_state);

    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check))
        .nest("/api/v1", api_routes)
        .fallback(not_found)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(
                    CorsLayer::new()
                        .allow_origin([
                            "http://localhost:3000".parse::<HeaderValue>().unwrap(),
                            "http://localhost".parse::<HeaderValue>().unwrap(),
                        ])
                        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
                        .allow_headers([
                            HeaderName::from_static("content-type"),
                            HeaderName::from_static("authorization"),
                            HeaderName::from_static("accept"),
                            HeaderName::from_static("origin"),
                            HeaderName::from_static("x-requested-with"),
                        ])
                        .allow_credentials(true),
                ),
        );

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("🚀 Personal Finance Management API starting on {}", addr);
    println!("📡 Core Endpoints:");
    println!("   POST /api/v1/auth/login, /auth/register, /auth/logout");
    println!("   GET  /api/v1/users, /users/:id");
    println!("   CRUD /api/v1/accounts, /accounts/:id");
    println!("   CRUD /api/v1/transactions, /transactions/:id");
    println!("   WS   /api/v1/ws (WebSocket)");
    println!("\n💰 Finance Feature Endpoints:");
    println!("   CRUD /api/v1/categories - Expense categorization");
    println!("   CRUD /api/v1/budgets - Budget management");
    println!("   CRUD /api/v1/bills - Bill tracking & recurring payments");
    println!("   CRUD /api/v1/goals - Financial goals & savings rules");
    println!("   CRUD /api/v1/debts - Debt management & payoff planning");
    println!("   GET  /api/v1/net-worth - Net worth tracking");
    println!("   CRUD /api/v1/assets, /liabilities - Asset/liability management");
    println!("   GET  /api/v1/notifications - Alerts & notifications");
    println!("   CRUD /api/v1/subscriptions - Subscription tracking");
    println!("   CRUD /api/v1/investments - Portfolio management");
    println!("   CRUD /api/v1/calendar/events - Financial calendar");
    println!("   GET  /api/v1/tax/* - Tax planning");
    println!("   GET  /api/v1/credit-score - Credit monitoring");
    println!("   CRUD /api/v1/insurance/policies - Insurance tracking");
    println!("   CRUD /api/v1/documents - Document management");
    println!("   GET  /api/v1/exchange-rates - Multi-currency support");
    println!("   CRUD /api/v1/income-sources - Income management");
    println!("   GET  /api/v1/financial-health/* - Financial wellness");
    println!("   GET  /api/v1/reports/* - Reports & analytics");
    println!("\n📈 Stock Market:");
    println!("   GET  /api/v1/stocks/quote/:symbol, /quotes, /search, /market-overview");
    println!("\n📊 Admin Endpoints (require authentication):");
    println!("   GET  /api/v1/admin/users, /roles, /permissions, /stats, /health");

    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("❌ Failed to bind to {}: {}", addr, e);
            return;
        }
    };

    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("❌ Server error: {}", err);
    }
}
