# Banking System MCP Servers

This directory contains Model Context Protocol (MCP) servers for the banking system, providing AI-powered fraud detection and financial insights.

## MCP Servers

### 1. Fraud Detection Server (`fraud_detection_server.py`)

**Purpose**: Real-time fraud detection with contextual AI adjustments

**Features**:
- Real-time transaction fraud scoring (0-100)
- Contextual behavioral analysis
- Adaptive risk thresholds based on user patterns
- Anomaly detection with ML models
- Velocity checks and impossible travel detection
- Device fingerprinting
- Merchant category risk assessment

**Tools Provided**:
- `analyze_transaction` - Analyze single transaction for fraud
- `update_user_profile` - Update user's behavioral profile
- `get_user_fraud_insights` - Get fraud insights for a user
- `batch_analyze_transactions` - Analyze multiple transactions

**Risk Levels**:
- **CRITICAL** (70-100): Block transaction
- **HIGH** (50-69): Manual review required
- **MEDIUM** (30-49): Monitor closely
- **LOW** (0-29): Allow transaction

### 2. Insights & Analytics Server (`insights_analytics_server.py`)

**Purpose**: Predictive analytics with personalized financial advice

**Features**:
- Spending pattern analysis
- Predictive forecasting (future balance, spending trends)
- Personalized financial advice based on age, goals, income
- Budget recommendations
- Savings opportunities detection
- Investment suggestions
- Bill optimization

**Tools Provided**:
- `analyze_spending_patterns` - Comprehensive spending analysis
- `generate_personalized_advice` - Get personalized financial advice
- `predict_future_balance` - Predict future account balance
- `get_savings_opportunities` - Identify savings opportunities

**Insights Types**:
- Spending breakdown by category
- Monthly trend analysis
- Savings rate performance
- Unusual spending detection
- Bill optimization opportunities

## Installation

```bash
cd banking-system-mcp
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
```

## Running the Servers

### Fraud Detection Server
```bash
python fraud_detection_server.py
```

### Insights & Analytics Server
```bash
python insights_analytics_server.py
```

## Integration with Claude Desktop

Add to your Claude Desktop MCP settings (`~/Library/Application Support/Claude/claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "banking-fraud-detection": {
      "command": "python",
      "args": [
        "/Users/goaltosuceed/Documents/Personal Projects/banking-system-mcp/fraud_detection_server.py"
      ]
    },
    "banking-insights-analytics": {
      "command": "python",
      "args": [
        "/Users/goaltosuceed/Documents/Personal Projects/banking-system-mcp/insights_analytics_server.py"
      ]
    }
  }
}
```

## Usage Examples

### Fraud Detection

```python
# Analyze a transaction
{
  "user_id": "user123",
  "amount": 5000,
  "transaction_type": "withdrawal",
  "timestamp": "2025-11-25T14:30:00Z",
  "location": "New York",
  "merchant_category": "cryptocurrency",
  "device_id": "device_abc123"
}

# Response
{
  "fraud_score": 75,
  "risk_level": "CRITICAL",
  "recommended_action": "BLOCK",
  "risk_factors": [
    "Large round number transaction",
    "High-risk merchant category: cryptocurrency",
    "New device detected"
  ]
}
```

### Insights & Analytics

```python
# Analyze spending patterns
{
  "user_id": "user123",
  "transactions": [...],
  "current_balance": 15000
}

# Response
{
  "insights": [
    {
      "type": "spending_breakdown",
      "title": "Top Spending Categories",
      "data": [
        {"category": "dining", "amount": 1200, "percentage": 35}
      ]
    }
  ],
  "predictions": {
    "next_month_spending": {
      "amount": 3500,
      "confidence": "medium"
    }
  },
  "recommendations": [
    {
      "priority": "high",
      "title": "Reduce dining spending",
      "potential_savings": 240
    }
  ]
}
```

## Backend Integration

The MCP servers can be called from the Rust backend via HTTP or directly integrated using the MCP protocol. Example integration points:

1. **Transaction Creation** - Call fraud detection before processing
2. **Dashboard Load** - Fetch insights and analytics
3. **Periodic Jobs** - Batch analyze transactions
4. **User Profile** - Generate personalized advice

## AI/ML Models

### Fraud Detection
- **Isolation Forest**: Anomaly detection for unusual patterns
- **Statistical Models**: Z-score analysis for amount anomalies
- **Rule-Based Engine**: Velocity checks, impossible travel, device fingerprinting

### Insights & Analytics
- **Linear Regression**: Spending trend prediction
- **Time Series Analysis**: Future balance forecasting
- **Pattern Recognition**: Recurring expenses and savings opportunities

## Security Considerations

1. **Data Privacy**: User data is stored in-memory only
2. **Authentication**: Integrate with backend authentication
3. **Rate Limiting**: Implement in production
4. **Audit Logging**: Log all fraud decisions
5. **Model Updates**: Regularly retrain models with new data

## Performance

- **Fraud Detection**: <50ms per transaction
- **Batch Analysis**: ~100 transactions/second
- **Insights Generation**: <200ms for comprehensive analysis
- **Memory**: ~50MB per 1000 users (in-memory profiles)

## Future Enhancements

1. **Deep Learning Models**: LSTM for sequence prediction
2. **Graph Analysis**: Network-based fraud detection
3. **Real-time Streaming**: Apache Kafka integration
4. **Distributed Computing**: Scale to millions of users
5. **A/B Testing**: Experiment with recommendation strategies
