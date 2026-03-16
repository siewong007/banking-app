use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info};
use diesel::prelude::*;
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::websocket::WsState;
use crate::auth_middleware::AuthUser;
use crate::schema::{accounts, stock_holdings, stock_transactions, transactions};
use crate::db::DbPool;

#[derive(Debug, Serialize, Deserialize)]
pub struct StockQuote {
    pub symbol: String,
    pub name: String,
    pub price: f64,
    pub change: f64,
    pub change_percent: f64,
    pub volume: i64,
    pub market_cap: Option<i64>,
    pub pe_ratio: Option<f64>,
    pub week_52_high: Option<f64>,
    pub week_52_low: Option<f64>,
    pub timestamp: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StockSearchResult {
    pub symbol: String,
    pub name: String,
    pub exchange: String,
    pub asset_type: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

// Mock stock data generator (replace with real API integration)
fn generate_mock_stock_data(symbol: &str) -> StockQuote {
    use rand::Rng;
    let mut rng = rand::thread_rng();

    let base_price = match symbol {
        "AAPL" => 175.0,
        "GOOGL" => 140.0,
        "MSFT" => 380.0,
        "AMZN" => 150.0,
        "TSLA" => 240.0,
        "META" => 350.0,
        "NVDA" => 500.0,
        "NFLX" => 450.0,
        _ => 100.0,
    };

    let change_percent = rng.gen_range(-5.0..5.0);
    let change = base_price * (change_percent / 100.0);
    let price = base_price + change;

    let name = match symbol {
        "AAPL" => "Apple Inc.",
        "GOOGL" => "Alphabet Inc.",
        "MSFT" => "Microsoft Corporation",
        "AMZN" => "Amazon.com Inc.",
        "TSLA" => "Tesla Inc.",
        "META" => "Meta Platforms Inc.",
        "NVDA" => "NVIDIA Corporation",
        "NFLX" => "Netflix Inc.",
        _ => "Unknown Company",
    };

    StockQuote {
        symbol: symbol.to_string(),
        name: name.to_string(),
        price,
        change,
        change_percent,
        volume: rng.gen_range(1_000_000..100_000_000),
        market_cap: Some(rng.gen_range(100_000_000_000..3_000_000_000_000)),
        pe_ratio: Some(rng.gen_range(10.0..50.0)),
        week_52_high: Some(price * 1.2),
        week_52_low: Some(price * 0.8),
        timestamp: chrono::Utc::now().timestamp(),
    }
}

// Get stock quote
pub async fn get_stock_quote(
    axum::extract::Path(symbol): axum::extract::Path<String>,
) -> Result<Json<ApiResponse<StockQuote>>, (StatusCode, Json<ApiResponse<StockQuote>>)> {
    info!("Fetching stock quote for symbol: {}", symbol);

    let symbol = symbol.to_uppercase();

    // TODO: Replace with real API call to financial data provider
    // For now, using mock data
    let stock_data = generate_mock_stock_data(&symbol);

    Ok(Json(ApiResponse {
        success: true,
        data: Some(stock_data),
        message: format!("Stock quote for {}", symbol),
    }))
}

// Get multiple stock quotes
pub async fn get_stock_quotes(
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<ApiResponse<Vec<StockQuote>>>, (StatusCode, Json<ApiResponse<Vec<StockQuote>>>)> {
    let symbols = params
        .get("symbols")
        .map(|s| s.split(',').map(|x| x.trim().to_uppercase()).collect::<Vec<_>>())
        .unwrap_or_else(|| vec!["AAPL".to_string(), "GOOGL".to_string(), "MSFT".to_string()]);

    info!("Fetching stock quotes for symbols: {:?}", symbols);

    let stock_data: Vec<StockQuote> = symbols
        .iter()
        .map(|symbol| generate_mock_stock_data(symbol))
        .collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(stock_data),
        message: "Stock quotes fetched successfully".to_string(),
    }))
}

// Search for stocks
pub async fn search_stocks(
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<ApiResponse<Vec<StockSearchResult>>>, (StatusCode, Json<ApiResponse<Vec<StockSearchResult>>>)> {
    let query = params.get("query").map(|s| s.to_uppercase()).unwrap_or_default();

    info!("Searching stocks with query: {}", query);

    // Mock search results
    let results = vec![
        StockSearchResult {
            symbol: "AAPL".to_string(),
            name: "Apple Inc.".to_string(),
            exchange: "NASDAQ".to_string(),
            asset_type: "Stock".to_string(),
        },
        StockSearchResult {
            symbol: "GOOGL".to_string(),
            name: "Alphabet Inc.".to_string(),
            exchange: "NASDAQ".to_string(),
            asset_type: "Stock".to_string(),
        },
        StockSearchResult {
            symbol: "MSFT".to_string(),
            name: "Microsoft Corporation".to_string(),
            exchange: "NASDAQ".to_string(),
            asset_type: "Stock".to_string(),
        },
    ];

    let filtered: Vec<_> = results
        .into_iter()
        .filter(|r| {
            r.symbol.contains(&query) || r.name.to_uppercase().contains(&query)
        })
        .collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(filtered),
        message: "Search completed".to_string(),
    }))
}

// Background task to stream stock updates via WebSocket
pub async fn start_stock_stream(ws_state: Arc<WsState>) {
    info!("Starting stock price streaming service");

    let symbols = vec!["AAPL", "GOOGL", "MSFT", "AMZN", "TSLA", "META", "NVDA", "NFLX"];

    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

        for symbol in &symbols {
            let stock = generate_mock_stock_data(symbol);

            crate::websocket::broadcast_stock_update(
                &ws_state,
                stock.symbol.clone(),
                stock.price,
                stock.change,
                stock.change_percent,
                stock.volume,
            );
        }
    }
}

// Get market overview
pub async fn get_market_overview(
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<ApiResponse<serde_json::Value>>)> {
    info!("Fetching market overview");

    use rand::Rng;
    let mut rng = rand::thread_rng();

    let overview = serde_json::json!({
        "indices": {
            "SP500": {
                "value": 4500.0 + rng.gen_range(-100.0..100.0),
                "change": rng.gen_range(-2.0..2.0),
                "change_percent": rng.gen_range(-1.5..1.5),
            },
            "NASDAQ": {
                "value": 14000.0 + rng.gen_range(-200.0..200.0),
                "change": rng.gen_range(-3.0..3.0),
                "change_percent": rng.gen_range(-2.0..2.0),
            },
            "DOW": {
                "value": 35000.0 + rng.gen_range(-300.0..300.0),
                "change": rng.gen_range(-2.5..2.5),
                "change_percent": rng.gen_range(-1.0..1.0),
            },
        },
        "sectors": {
            "technology": { "change_percent": rng.gen_range(-3.0..3.0) },
            "healthcare": { "change_percent": rng.gen_range(-2.0..2.0) },
            "finance": { "change_percent": rng.gen_range(-2.5..2.5) },
            "energy": { "change_percent": rng.gen_range(-4.0..4.0) },
            "consumer": { "change_percent": rng.gen_range(-2.0..2.0) },
        },
        "trending": ["AAPL", "TSLA", "NVDA", "META"],
        "timestamp": chrono::Utc::now().timestamp(),
    });

    Ok(Json(ApiResponse {
        success: true,
        data: Some(overview),
        message: "Market overview fetched successfully".to_string(),
    }))
}

// ===================================================================
// Stock Trading Models and Database Structures
// ===================================================================

#[derive(Debug, Serialize, Deserialize, Queryable, Insertable)]
#[diesel(table_name = stock_holdings)]
pub struct StockHolding {
    pub id: i64,
    pub user_id: i64,
    pub account_id: i64,
    pub symbol: String,
    pub company_name: String,
    pub quantity: BigDecimal,
    pub average_purchase_price: BigDecimal,
    pub total_invested: BigDecimal,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = stock_holdings)]
pub struct NewStockHolding {
    pub user_id: i64,
    pub account_id: i64,
    pub symbol: String,
    pub company_name: String,
    pub quantity: BigDecimal,
    pub average_purchase_price: BigDecimal,
    pub total_invested: BigDecimal,
}

#[derive(Debug, Serialize, Deserialize, Queryable, Insertable)]
#[diesel(table_name = stock_transactions)]
pub struct StockTransaction {
    pub id: i64,
    pub user_id: i64,
    pub account_id: i64,
    pub holding_id: Option<i64>,
    pub transaction_type: String,
    pub symbol: String,
    pub company_name: String,
    pub quantity: BigDecimal,
    pub price_per_share: BigDecimal,
    pub total_amount: BigDecimal,
    pub fees: BigDecimal,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = stock_transactions)]
pub struct NewStockTransaction {
    pub user_id: i64,
    pub account_id: i64,
    pub holding_id: Option<i64>,
    pub transaction_type: String,
    pub symbol: String,
    pub company_name: String,
    pub quantity: BigDecimal,
    pub price_per_share: BigDecimal,
    pub total_amount: BigDecimal,
    pub fees: BigDecimal,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct BuyStockRequest {
    pub account_id: i64,
    pub symbol: String,
    pub quantity: f64,
}

#[derive(Debug, Serialize)]
pub struct BuyStockResponse {
    pub transaction_id: i64,
    pub holding_id: i64,
    pub symbol: String,
    pub quantity: String,
    pub price_per_share: String,
    pub total_cost: String,
    pub new_balance: String,
}

// ===================================================================
// Buy Stock Endpoint
// ===================================================================

pub async fn buy_stock(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
    Json(req): Json<BuyStockRequest>,
) -> Result<Json<ApiResponse<BuyStockResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    info!("User {} buying {} shares of {}", claims.sub, req.quantity, req.symbol);

    let mut conn = pool.get().map_err(|e| {
        error!("Database connection error: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Database connection error".to_string(),
            }),
        )
    })?;

    // Validate quantity
    if req.quantity <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Quantity must be greater than 0".to_string(),
            }),
        ));
    }

    // Get current stock price
    let stock_quote = generate_mock_stock_data(&req.symbol.to_uppercase());
    let price_per_share = BigDecimal::from_str(&stock_quote.price.to_string())
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Failed to parse stock price".to_string(),
                }),
            )
        })?;

    let quantity_bd = BigDecimal::from_str(&req.quantity.to_string())
        .map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Invalid quantity".to_string(),
                }),
            )
        })?;

    let total_cost = &price_per_share * &quantity_bd;
    let fees = BigDecimal::from(0); // No fees for now

    // Start transaction
    conn.transaction::<_, diesel::result::Error, _>(|conn| {
        // Get and verify account
        let account: (i64, i64, BigDecimal, bool) = accounts::table
            .filter(accounts::id.eq(req.account_id))
            .filter(accounts::user_id.eq(claims.sub.parse::<i64>().unwrap()))
            .select((accounts::id, accounts::user_id, accounts::balance, accounts::is_active))
            .first(conn)?;

        if !account.3 {
            return Err(diesel::result::Error::RollbackTransaction);
        }

        // Check sufficient balance
        if account.2 < total_cost {
            return Err(diesel::result::Error::RollbackTransaction);
        }

        // Deduct from account balance
        let new_balance = &account.2 - &total_cost;
        diesel::update(accounts::table.filter(accounts::id.eq(req.account_id)))
            .set(accounts::balance.eq(&new_balance))
            .execute(conn)?;

        // Create or update stock holding
        let existing_holding: Option<(i64, BigDecimal, BigDecimal, BigDecimal)> = stock_holdings::table
            .filter(stock_holdings::account_id.eq(req.account_id))
            .filter(stock_holdings::symbol.eq(&req.symbol.to_uppercase()))
            .select((
                stock_holdings::id,
                stock_holdings::quantity,
                stock_holdings::average_purchase_price,
                stock_holdings::total_invested,
            ))
            .first(conn)
            .optional()?;

        let holding_id = if let Some((id, existing_qty, existing_avg, existing_total)) = existing_holding {
            // Update existing holding
            let new_quantity = &existing_qty + &quantity_bd;
            let new_total_invested = &existing_total + &total_cost;
            let new_avg_price = &new_total_invested / &new_quantity;

            diesel::update(stock_holdings::table.filter(stock_holdings::id.eq(id)))
                .set((
                    stock_holdings::quantity.eq(&new_quantity),
                    stock_holdings::average_purchase_price.eq(&new_avg_price),
                    stock_holdings::total_invested.eq(&new_total_invested),
                    stock_holdings::updated_at.eq(chrono::Utc::now()),
                ))
                .execute(conn)?;

            id
        } else {
            // Create new holding
            let new_holding = NewStockHolding {
                user_id: claims.sub.parse::<i64>().unwrap(),
                account_id: req.account_id,
                symbol: req.symbol.to_uppercase(),
                company_name: stock_quote.name.clone(),
                quantity: quantity_bd.clone(),
                average_purchase_price: price_per_share.clone(),
                total_invested: total_cost.clone(),
            };

            diesel::insert_into(stock_holdings::table)
                .values(&new_holding)
                .returning(stock_holdings::id)
                .get_result(conn)?
        };

        // Create stock transaction record
        let stock_tx = NewStockTransaction {
            user_id: claims.sub.parse::<i64>().unwrap(),
            account_id: req.account_id,
            holding_id: Some(holding_id),
            transaction_type: "BUY".to_string(),
            symbol: req.symbol.to_uppercase(),
            company_name: stock_quote.name.clone(),
            quantity: quantity_bd.clone(),
            price_per_share: price_per_share.clone(),
            total_amount: total_cost.clone(),
            fees: fees.clone(),
            status: "COMPLETED".to_string(),
        };

        let stock_tx_id: i64 = diesel::insert_into(stock_transactions::table)
            .values(&stock_tx)
            .returning(stock_transactions::id)
            .get_result(conn)?;

        Ok((stock_tx_id, holding_id, new_balance))
    })
    .map_err(|e| {
        error!("Transaction failed: {:?}", e);
        (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Insufficient balance or invalid account".to_string(),
            }),
        )
    })
    .map(|(tx_id, holding_id, new_balance)| {
        Json(ApiResponse {
            success: true,
            data: Some(BuyStockResponse {
                transaction_id: tx_id,
                holding_id,
                symbol: req.symbol.to_uppercase(),
                quantity: req.quantity.to_string(),
                price_per_share: price_per_share.to_string(),
                total_cost: total_cost.to_string(),
                new_balance: new_balance.to_string(),
            }),
            message: format!("Successfully purchased {} shares of {}", req.quantity, req.symbol),
        })
    })
}

//===================================================================
// Get User's Stock Holdings/Portfolio
// ===================================================================

pub async fn get_portfolio(
    AuthUser(claims): AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<ApiResponse<Vec<serde_json::Value>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let mut conn = pool.get().map_err(|e| {
        error!("Database connection error: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Database connection error".to_string(),
            }),
        )
    })?;

    let user_id = claims.sub.parse::<i64>().map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Invalid user ID".to_string(),
            }),
        )
    })?;

    let holdings: Vec<(String, String, BigDecimal, BigDecimal, BigDecimal)> = stock_holdings::table
        .filter(stock_holdings::user_id.eq(user_id))
        .select((
            stock_holdings::symbol,
            stock_holdings::company_name,
            stock_holdings::quantity,
            stock_holdings::average_purchase_price,
            stock_holdings::total_invested,
        ))
        .load(&mut conn)
        .map_err(|e| {
            error!("Failed to fetch portfolio: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    success: false,
                    data: None,
                    message: "Failed to fetch portfolio".to_string(),
                }),
            )
        })?;

    let portfolio: Vec<serde_json::Value> = holdings
        .iter()
        .map(|(symbol, name, qty, avg_price, total_invested)| {
            let current_quote = generate_mock_stock_data(symbol);
            let current_value = current_quote.price * qty.to_string().parse::<f64>().unwrap_or(0.0);
            let profit_loss = current_value - total_invested.to_string().parse::<f64>().unwrap_or(0.0);
            let profit_loss_pct = if current_value > 0.0 {
                (profit_loss / total_invested.to_string().parse::<f64>().unwrap_or(1.0)) * 100.0
            } else {
                0.0
            };

            serde_json::json!({
                "symbol": symbol,
                "company_name": name,
                "quantity": qty.to_string(),
                "average_purchase_price": avg_price.to_string(),
                "current_price": current_quote.price,
                "total_invested": total_invested.to_string(),
                "current_value": current_value,
                "profit_loss": profit_loss,
                "profit_loss_percent": profit_loss_pct,
            })
        })
        .collect();

    Ok(Json(ApiResponse {
        success: true,
        data: Some(portfolio),
        message: "Portfolio fetched successfully".to_string(),
    }))
}
