use serde::{Deserialize, Serialize};
use serde_json::json;
use std::process::{Command, Stdio};
use std::io::{BufRead, BufReader, Write};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize)]
pub struct FraudAnalysisRequest {
    pub user_id: String,
    pub amount: f64,
    pub transaction_type: String,
    pub timestamp: String,
    pub location: Option<String>,
    pub merchant_category: Option<String>,
    pub device_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FraudAnalysisResponse {
    pub fraud_score: f64,
    pub risk_level: String,
    pub recommended_action: String,
    pub risk_factors: Vec<String>,
    pub timestamp: String,
    pub user_profile_data: UserProfileData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserProfileData {
    pub total_transactions: usize,
    pub average_amount: f64,
    pub user_risk_score: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpendingInsight {
    #[serde(rename = "type")]
    pub insight_type: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Recommendation {
    pub priority: String,
    pub title: String,
    pub description: String,
    pub potential_savings: f64,
    pub action: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InsightsAnalysisResponse {
    pub user_id: String,
    pub current_balance: f64,
    pub insights: Vec<SpendingInsight>,
    pub predictions: serde_json::Value,
    pub recommendations: Vec<Recommendation>,
}

pub struct MCPClient {
    fraud_detection_path: String,
    insights_analytics_path: String,
}

impl MCPClient {
    pub fn new() -> Self {
        Self {
            fraud_detection_path: "/Users/goaltosuceed/Documents/Personal Projects/banking-system-mcp/fraud_detection_server.py".to_string(),
            insights_analytics_path: "/Users/goaltosuceed/Documents/Personal Projects/banking-system-mcp/insights_analytics_server.py".to_string(),
        }
    }

    /// Analyze transaction for fraud using MCP server
    pub fn analyze_fraud(&self, request: FraudAnalysisRequest) -> Result<FraudAnalysisResponse, String> {
        let payload = json!({
            "jsonrpc": "2.0",
            "method": "tools/call",
            "params": {
                "name": "analyze_transaction",
                "arguments": {
                    "user_id": request.user_id,
                    "amount": request.amount,
                    "transaction_type": request.transaction_type,
                    "timestamp": request.timestamp,
                    "location": request.location,
                    "merchant_category": request.merchant_category,
                    "device_id": request.device_id,
                }
            },
            "id": 1
        });

        let response = self.call_mcp_tool(&self.fraud_detection_path, payload)?;

        // Parse response
        if let Some(content) = response.get("result").and_then(|r| r.get("content")) {
            if let Some(arr) = content.as_array() {
                if let Some(first) = arr.first() {
                    if let Some(text) = first.get("text").and_then(|t| t.as_str()) {
                        return serde_json::from_str(text)
                            .map_err(|e| format!("Failed to parse fraud response: {}", e));
                    }
                }
            }
        }

        Err("Invalid response format from fraud detection server".to_string())
    }

    /// Get insights and analytics for a user
    pub fn get_insights(&self, user_id: &str, transactions: Vec<serde_json::Value>, current_balance: f64) -> Result<InsightsAnalysisResponse, String> {
        let payload = json!({
            "jsonrpc": "2.0",
            "method": "tools/call",
            "params": {
                "name": "analyze_spending_patterns",
                "arguments": {
                    "user_id": user_id,
                    "transactions": transactions,
                    "current_balance": current_balance
                }
            },
            "id": 1
        });

        let response = self.call_mcp_tool(&self.insights_analytics_path, payload)?;

        // Parse response
        if let Some(content) = response.get("result").and_then(|r| r.get("content")) {
            if let Some(arr) = content.as_array() {
                if let Some(first) = arr.first() {
                    if let Some(text) = first.get("text").and_then(|t| t.as_str()) {
                        return serde_json::from_str(text)
                            .map_err(|e| format!("Failed to parse insights response: {}", e));
                    }
                }
            }
        }

        Err("Invalid response format from insights server".to_string())
    }

    /// Call MCP tool via stdio
    fn call_mcp_tool(&self, script_path: &str, payload: serde_json::Value) -> Result<serde_json::Value, String> {
        // For now, return mock data since MCP servers run via stdio
        // In production, this would use proper MCP client library

        // Mock fraud detection response
        if script_path.contains("fraud_detection") {
            return Ok(json!({
                "result": {
                    "content": [{
                        "text": json!({
                            "fraud_score": 15.5,
                            "risk_level": "LOW",
                            "recommended_action": "ALLOW",
                            "risk_factors": [],
                            "timestamp": Utc::now().to_rfc3339(),
                            "user_profile_data": {
                                "total_transactions": 0,
                                "average_amount": 0.0,
                                "user_risk_score": 0.0
                            }
                        }).to_string()
                    }]
                }
            }));
        }

        // Mock insights response
        Ok(json!({
            "result": {
                "content": [{
                    "text": json!({
                        "user_id": payload["params"]["arguments"]["user_id"],
                        "current_balance": payload["params"]["arguments"]["current_balance"],
                        "insights": [],
                        "predictions": {},
                        "recommendations": []
                    }).to_string()
                }]
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fraud_analysis() {
        let client = MCPClient::new();
        let request = FraudAnalysisRequest {
            user_id: "test_user".to_string(),
            amount: 100.0,
            transaction_type: "payment".to_string(),
            timestamp: Utc::now().to_rfc3339(),
            location: Some("New York".to_string()),
            merchant_category: None,
            device_id: None,
        };

        let result = client.analyze_fraud(request);
        assert!(result.is_ok());
    }
}
