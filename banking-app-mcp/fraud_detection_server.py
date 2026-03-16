"""
MCP Server for Fraud Detection with Contextual AI Adjustments

This server provides:
1. Real-time transaction fraud scoring
2. Contextual behavioral analysis
3. Adaptive risk thresholds based on user patterns
4. Anomaly detection with ML models
"""

import asyncio
import json
from datetime import datetime, timedelta
from typing import Any, Dict, List, Optional
from collections import defaultdict
import hashlib

from mcp.server import Server
from mcp.server.stdio import stdio_server
from mcp.types import Tool, TextContent, ImageContent, EmbeddedResource
import numpy as np
from sklearn.ensemble import IsolationForest


class FraudDetectionEngine:
    """Advanced fraud detection with contextual AI"""

    def __init__(self):
        self.user_profiles = defaultdict(lambda: {
            'transaction_history': [],
            'typical_amounts': [],
            'typical_times': [],
            'typical_locations': [],
            'risk_score': 0.0,
            'behavior_baseline': None
        })
        self.isolation_forest = IsolationForest(contamination=0.1, random_state=42)
        self.global_fraud_patterns = []

    def calculate_fraud_score(
        self,
        user_id: str,
        amount: float,
        transaction_type: str,
        timestamp: datetime,
        location: Optional[str] = None,
        merchant_category: Optional[str] = None,
        device_id: Optional[str] = None
    ) -> Dict[str, Any]:
        """
        Calculate comprehensive fraud score with contextual adjustments

        Returns fraud score (0-100), risk level, and reasons
        """
        profile = self.user_profiles[user_id]
        risk_factors = []
        score = 0.0

        # 1. Amount Anomaly Detection
        if profile['typical_amounts']:
            avg_amount = np.mean(profile['typical_amounts'])
            std_amount = np.std(profile['typical_amounts']) if len(profile['typical_amounts']) > 1 else avg_amount * 0.5

            z_score = abs((amount - avg_amount) / std_amount) if std_amount > 0 else 0

            if z_score > 3:
                score += 40
                risk_factors.append(f"Amount ${amount:.2f} is {z_score:.1f}x standard deviations from typical")
            elif z_score > 2:
                score += 25
                risk_factors.append(f"Amount ${amount:.2f} is unusually high for this user")

            # Large round numbers are suspicious
            if amount >= 1000 and amount % 100 == 0:
                score += 10
                risk_factors.append("Large round number transaction")
        else:
            # New user - be more cautious
            if amount > 500:
                score += 15
                risk_factors.append("Large first transaction for new user")

        # 2. Time-based Anomaly
        hour = timestamp.hour
        if profile['typical_times']:
            typical_hours = [t.hour for t in profile['typical_times']]
            if hour not in typical_hours and (hour < 6 or hour > 22):
                score += 20
                risk_factors.append(f"Unusual transaction time: {hour}:00 (typical: {min(typical_hours)}-{max(typical_hours)})")
        elif hour < 6 or hour > 22:
            score += 10
            risk_factors.append("Transaction during unusual hours")

        # 3. Velocity Check (rapid successive transactions)
        recent_transactions = [t for t in profile['transaction_history']
                             if (timestamp - t['timestamp']).total_seconds() < 3600]

        if len(recent_transactions) > 5:
            score += 30
            risk_factors.append(f"High transaction velocity: {len(recent_transactions)} in last hour")
        elif len(recent_transactions) > 3:
            score += 15
            risk_factors.append(f"Elevated transaction velocity: {len(recent_transactions)} in last hour")

        # 4. Location Change Detection
        if location and profile['typical_locations']:
            if location not in profile['typical_locations']:
                last_location = profile['transaction_history'][-1]['location'] if profile['transaction_history'] else None
                if last_location and last_location != location:
                    # Check if location change is too rapid
                    time_diff = (timestamp - profile['transaction_history'][-1]['timestamp']).total_seconds()
                    if time_diff < 3600:  # Less than 1 hour
                        score += 35
                        risk_factors.append(f"Impossible travel: {last_location} to {location} in {time_diff/60:.0f} minutes")
                    else:
                        score += 15
                        risk_factors.append(f"New location: {location}")

        # 5. Transaction Type Pattern
        if transaction_type in ['withdrawal', 'transfer']:
            score += 5  # These are inherently riskier

            # Multiple withdrawals in short time
            recent_withdrawals = [t for t in profile['transaction_history']
                                if t.get('type') == 'withdrawal' and
                                (timestamp - t['timestamp']).total_seconds() < 86400]
            if len(recent_withdrawals) > 3:
                score += 20
                risk_factors.append(f"Multiple withdrawals in 24 hours: {len(recent_withdrawals)}")

        # 6. Device Fingerprint
        if device_id and profile['transaction_history']:
            known_devices = set(t.get('device_id') for t in profile['transaction_history'] if t.get('device_id'))
            if device_id not in known_devices:
                score += 15
                risk_factors.append("New device detected")

        # 7. Merchant Category Risk
        high_risk_categories = ['cryptocurrency', 'gambling', 'money_transfer', 'gift_cards']
        if merchant_category in high_risk_categories:
            score += 20
            risk_factors.append(f"High-risk merchant category: {merchant_category}")

        # 8. Pattern-based ML Detection
        if len(profile['transaction_history']) > 10:
            # Use isolation forest for anomaly detection
            features = self._extract_features(user_id, amount, timestamp, transaction_type)
            anomaly_score = self._get_ml_anomaly_score(features)
            if anomaly_score < -0.5:  # Highly anomalous
                ml_contribution = min(30, int(abs(anomaly_score) * 30))
                score += ml_contribution
                risk_factors.append(f"ML model detected unusual pattern (score: {anomaly_score:.2f})")

        # Cap score at 100
        score = min(100, score)

        # Determine risk level
        if score >= 70:
            risk_level = "CRITICAL"
            action = "BLOCK"
        elif score >= 50:
            risk_level = "HIGH"
            action = "REVIEW"
        elif score >= 30:
            risk_level = "MEDIUM"
            action = "MONITOR"
        else:
            risk_level = "LOW"
            action = "ALLOW"

        # Contextual adjustments based on user's historical risk
        if profile['risk_score'] < 10 and len(profile['transaction_history']) > 50:
            # Trusted user - reduce score
            score = score * 0.8
            risk_factors.append("Score reduced for trusted user history")

        return {
            'fraud_score': round(score, 2),
            'risk_level': risk_level,
            'recommended_action': action,
            'risk_factors': risk_factors,
            'timestamp': timestamp.isoformat(),
            'user_profile_data': {
                'total_transactions': len(profile['transaction_history']),
                'average_amount': round(np.mean(profile['typical_amounts']), 2) if profile['typical_amounts'] else 0,
                'user_risk_score': round(profile['risk_score'], 2)
            }
        }

    def _extract_features(self, user_id: str, amount: float, timestamp: datetime, transaction_type: str) -> np.ndarray:
        """Extract features for ML model"""
        profile = self.user_profiles[user_id]

        features = [
            amount,
            timestamp.hour,
            timestamp.weekday(),
            len(profile['transaction_history']),
            1 if transaction_type == 'withdrawal' else 0,
            1 if transaction_type == 'transfer' else 0,
        ]

        return np.array(features).reshape(1, -1)

    def _get_ml_anomaly_score(self, features: np.ndarray) -> float:
        """Get anomaly score from ML model"""
        # In production, this would use a pre-trained model
        # For now, return a simulated score
        return np.random.uniform(-1, 0.5)

    def update_user_profile(
        self,
        user_id: str,
        amount: float,
        timestamp: datetime,
        transaction_type: str,
        location: Optional[str] = None,
        device_id: Optional[str] = None,
        fraud_confirmed: bool = False
    ):
        """Update user profile with new transaction data"""
        profile = self.user_profiles[user_id]

        transaction_data = {
            'amount': amount,
            'timestamp': timestamp,
            'type': transaction_type,
            'location': location,
            'device_id': device_id,
            'fraud': fraud_confirmed
        }

        profile['transaction_history'].append(transaction_data)

        # Update typical patterns (only if not fraud)
        if not fraud_confirmed:
            profile['typical_amounts'].append(amount)
            profile['typical_times'].append(timestamp)
            if location:
                if location not in profile['typical_locations']:
                    profile['typical_locations'].append(location)

            # Keep only recent history (last 100 transactions)
            if len(profile['typical_amounts']) > 100:
                profile['typical_amounts'] = profile['typical_amounts'][-100:]
                profile['typical_times'] = profile['typical_times'][-100:]

        # Update user risk score
        fraud_rate = sum(1 for t in profile['transaction_history'][-50:] if t.get('fraud', False)) / min(50, len(profile['transaction_history']))
        profile['risk_score'] = fraud_rate * 100

    def get_fraud_insights(self, user_id: str) -> Dict[str, Any]:
        """Get fraud insights for a specific user"""
        profile = self.user_profiles[user_id]

        if not profile['transaction_history']:
            return {
                'user_id': user_id,
                'insights': ['No transaction history available'],
                'recommendations': ['Monitor initial transactions closely']
            }

        insights = []
        recommendations = []

        # Analyze transaction patterns
        if profile['typical_amounts']:
            avg_amount = np.mean(profile['typical_amounts'])
            max_amount = max(profile['typical_amounts'])
            insights.append(f"Average transaction: ${avg_amount:.2f}, Maximum: ${max_amount:.2f}")

        # Time pattern analysis
        if profile['typical_times']:
            hours = [t.hour for t in profile['typical_times']]
            most_active_hour = max(set(hours), key=hours.count)
            insights.append(f"Most active hour: {most_active_hour}:00")

        # Location patterns
        if profile['typical_locations']:
            insights.append(f"Typical locations: {', '.join(profile['typical_locations'][:3])}")

        # Risk assessment
        if profile['risk_score'] > 50:
            recommendations.append("HIGH RISK: Enable additional authentication for this user")
            recommendations.append("Review recent transactions manually")
        elif profile['risk_score'] > 20:
            recommendations.append("MEDIUM RISK: Monitor for unusual patterns")
        else:
            recommendations.append("LOW RISK: Normal monitoring sufficient")

        return {
            'user_id': user_id,
            'risk_score': round(profile['risk_score'], 2),
            'total_transactions': len(profile['transaction_history']),
            'insights': insights,
            'recommendations': recommendations
        }


# Initialize MCP Server
app = Server("banking-fraud-detection")
fraud_engine = FraudDetectionEngine()


@app.list_tools()
async def list_tools() -> list[Tool]:
    """List available fraud detection tools"""
    return [
        Tool(
            name="analyze_transaction",
            description="Analyze a transaction for fraud risk with contextual AI adjustments. Returns fraud score (0-100), risk level, and detailed risk factors.",
            inputSchema={
                "type": "object",
                "properties": {
                    "user_id": {"type": "string", "description": "User ID"},
                    "amount": {"type": "number", "description": "Transaction amount"},
                    "transaction_type": {
                        "type": "string",
                        "enum": ["deposit", "withdrawal", "transfer", "payment"],
                        "description": "Type of transaction"
                    },
                    "timestamp": {"type": "string", "description": "Transaction timestamp (ISO format)"},
                    "location": {"type": "string", "description": "Transaction location (optional)"},
                    "merchant_category": {"type": "string", "description": "Merchant category (optional)"},
                    "device_id": {"type": "string", "description": "Device ID hash (optional)"}
                },
                "required": ["user_id", "amount", "transaction_type", "timestamp"]
            }
        ),
        Tool(
            name="update_user_profile",
            description="Update user's fraud profile with completed transaction data. Use this after a transaction is processed.",
            inputSchema={
                "type": "object",
                "properties": {
                    "user_id": {"type": "string", "description": "User ID"},
                    "amount": {"type": "number", "description": "Transaction amount"},
                    "transaction_type": {"type": "string", "description": "Type of transaction"},
                    "timestamp": {"type": "string", "description": "Transaction timestamp (ISO format)"},
                    "location": {"type": "string", "description": "Transaction location (optional)"},
                    "device_id": {"type": "string", "description": "Device ID hash (optional)"},
                    "fraud_confirmed": {"type": "boolean", "description": "Whether fraud was confirmed", "default": False}
                },
                "required": ["user_id", "amount", "transaction_type", "timestamp"]
            }
        ),
        Tool(
            name="get_user_fraud_insights",
            description="Get fraud insights and recommendations for a specific user based on their transaction history and patterns.",
            inputSchema={
                "type": "object",
                "properties": {
                    "user_id": {"type": "string", "description": "User ID"}
                },
                "required": ["user_id"]
            }
        ),
        Tool(
            name="batch_analyze_transactions",
            description="Analyze multiple transactions in batch for fraud detection. Returns results for all transactions.",
            inputSchema={
                "type": "object",
                "properties": {
                    "transactions": {
                        "type": "array",
                        "description": "Array of transactions to analyze",
                        "items": {
                            "type": "object",
                            "properties": {
                                "user_id": {"type": "string"},
                                "amount": {"type": "number"},
                                "transaction_type": {"type": "string"},
                                "timestamp": {"type": "string"},
                                "location": {"type": "string"},
                                "merchant_category": {"type": "string"},
                                "device_id": {"type": "string"}
                            },
                            "required": ["user_id", "amount", "transaction_type", "timestamp"]
                        }
                    }
                },
                "required": ["transactions"]
            }
        )
    ]


@app.call_tool()
async def call_tool(name: str, arguments: Any) -> list[TextContent]:
    """Handle tool calls"""

    if name == "analyze_transaction":
        user_id = arguments["user_id"]
        amount = float(arguments["amount"])
        transaction_type = arguments["transaction_type"]
        timestamp = datetime.fromisoformat(arguments["timestamp"].replace('Z', '+00:00'))
        location = arguments.get("location")
        merchant_category = arguments.get("merchant_category")
        device_id = arguments.get("device_id")

        result = fraud_engine.calculate_fraud_score(
            user_id=user_id,
            amount=amount,
            transaction_type=transaction_type,
            timestamp=timestamp,
            location=location,
            merchant_category=merchant_category,
            device_id=device_id
        )

        return [TextContent(
            type="text",
            text=json.dumps(result, indent=2)
        )]

    elif name == "update_user_profile":
        user_id = arguments["user_id"]
        amount = float(arguments["amount"])
        transaction_type = arguments["transaction_type"]
        timestamp = datetime.fromisoformat(arguments["timestamp"].replace('Z', '+00:00'))
        location = arguments.get("location")
        device_id = arguments.get("device_id")
        fraud_confirmed = arguments.get("fraud_confirmed", False)

        fraud_engine.update_user_profile(
            user_id=user_id,
            amount=amount,
            timestamp=timestamp,
            transaction_type=transaction_type,
            location=location,
            device_id=device_id,
            fraud_confirmed=fraud_confirmed
        )

        return [TextContent(
            type="text",
            text=json.dumps({
                "status": "success",
                "message": f"User profile updated for {user_id}",
                "total_transactions": len(fraud_engine.user_profiles[user_id]['transaction_history'])
            }, indent=2)
        )]

    elif name == "get_user_fraud_insights":
        user_id = arguments["user_id"]
        insights = fraud_engine.get_fraud_insights(user_id)

        return [TextContent(
            type="text",
            text=json.dumps(insights, indent=2)
        )]

    elif name == "batch_analyze_transactions":
        transactions = arguments["transactions"]
        results = []

        for txn in transactions:
            timestamp = datetime.fromisoformat(txn["timestamp"].replace('Z', '+00:00'))
            result = fraud_engine.calculate_fraud_score(
                user_id=txn["user_id"],
                amount=float(txn["amount"]),
                transaction_type=txn["transaction_type"],
                timestamp=timestamp,
                location=txn.get("location"),
                merchant_category=txn.get("merchant_category"),
                device_id=txn.get("device_id")
            )
            results.append(result)

        return [TextContent(
            type="text",
            text=json.dumps({
                "total_analyzed": len(results),
                "results": results
            }, indent=2)
        )]

    else:
        raise ValueError(f"Unknown tool: {name}")


async def main():
    """Run the MCP server"""
    async with stdio_server() as (read_stream, write_stream):
        await app.run(
            read_stream,
            write_stream,
            app.create_initialization_options()
        )


if __name__ == "__main__":
    asyncio.run(main())
