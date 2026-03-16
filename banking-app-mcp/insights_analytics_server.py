"""
MCP Server for Insights and Analytics with Predictive Personalized Advice

This server provides:
1. Spending pattern analysis and predictions
2. Personalized financial advice
3. Budget recommendations
4. Savings opportunities detection
5. Investment suggestions based on behavior
"""

import asyncio
import json
from datetime import datetime, timedelta
from typing import Any, Dict, List, Optional
from collections import defaultdict
import calendar

from mcp.server import Server
from mcp.server.stdio import stdio_server
from mcp.types import Tool, TextContent
import numpy as np
from sklearn.linear_model import LinearRegression


class InsightsAnalyticsEngine:
    """Advanced analytics with predictive personalized advice"""

    def __init__(self):
        self.user_analytics = defaultdict(lambda: {
            'spending_by_category': defaultdict(float),
            'monthly_spending': defaultdict(float),
            'income_sources': defaultdict(float),
            'savings_rate': [],
            'transaction_times': [],
            'goals': [],
            'recommendations_history': []
        })

    def analyze_spending_patterns(
        self,
        user_id: str,
        transactions: List[Dict[str, Any]],
        current_balance: float
    ) -> Dict[str, Any]:
        """
        Analyze spending patterns and generate insights
        """
        analytics = self.user_analytics[user_id]
        insights = []
        predictions = {}
        recommendations = []

        if not transactions:
            return {
                'insights': ['No transaction data available'],
                'predictions': {},
                'recommendations': ['Start tracking your expenses to get personalized insights']
            }

        # 1. Categorize and sum spending
        category_spending = defaultdict(float)
        monthly_data = defaultdict(lambda: {'income': 0, 'expenses': 0})

        for txn in transactions:
            amount = abs(float(txn.get('amount', 0)))
            category = txn.get('category', 'uncategorized')
            txn_type = txn.get('type', 'unknown')
            timestamp = datetime.fromisoformat(txn.get('timestamp', datetime.now().isoformat()).replace('Z', '+00:00'))

            month_key = f"{timestamp.year}-{timestamp.month:02d}"

            if txn_type in ['withdrawal', 'payment', 'transfer_out']:
                category_spending[category] += amount
                monthly_data[month_key]['expenses'] += amount
            elif txn_type in ['deposit', 'income', 'transfer_in']:
                monthly_data[month_key]['income'] += amount

        # Update analytics cache
        analytics['spending_by_category'] = dict(category_spending)

        # 2. Identify top spending categories
        if category_spending:
            sorted_categories = sorted(category_spending.items(), key=lambda x: x[1], reverse=True)
            top_3 = sorted_categories[:3]

            total_spending = sum(category_spending.values())
            insights.append({
                'type': 'spending_breakdown',
                'title': 'Top Spending Categories',
                'data': [
                    {
                        'category': cat,
                        'amount': round(amt, 2),
                        'percentage': round((amt / total_spending) * 100, 1)
                    }
                    for cat, amt in top_3
                ]
            })

            # Check for overspending in specific categories
            for category, amount in top_3:
                percentage = (amount / total_spending) * 100
                if percentage > 40:
                    recommendations.append({
                        'priority': 'high',
                        'title': f'Reduce {category} spending',
                        'description': f'You\'re spending {percentage:.1f}% of your budget on {category}. Consider setting a limit.',
                        'potential_savings': round(amount * 0.2, 2),
                        'action': f'Set a monthly budget of ${amount * 0.8:.2f} for {category}'
                    })

        # 3. Monthly trend analysis and prediction
        if len(monthly_data) >= 3:
            months = sorted(monthly_data.keys())
            recent_months = months[-6:]  # Last 6 months

            monthly_expenses = [monthly_data[m]['expenses'] for m in recent_months]
            monthly_income = [monthly_data[m]['income'] for m in recent_months]

            # Predict next month's spending
            if len(monthly_expenses) >= 3:
                X = np.array(range(len(monthly_expenses))).reshape(-1, 1)
                y = np.array(monthly_expenses)

                model = LinearRegression()
                model.fit(X, y)

                next_month_idx = len(monthly_expenses)
                predicted_spending = model.predict([[next_month_idx]])[0]

                predictions['next_month_spending'] = {
                    'amount': round(predicted_spending, 2),
                    'confidence': 'medium' if len(monthly_expenses) >= 6 else 'low'
                }

                # Compare with current month
                current_avg = np.mean(monthly_expenses[-3:])
                if predicted_spending > current_avg * 1.2:
                    insights.append({
                        'type': 'prediction',
                        'title': 'Spending Trend Alert',
                        'message': f'Your spending is trending up. Predicted next month: ${predicted_spending:.2f}',
                        'change_percentage': round(((predicted_spending - current_avg) / current_avg) * 100, 1)
                    })

            # 4. Savings rate analysis
            savings_rates = []
            for month in recent_months:
                income = monthly_data[month]['income']
                expenses = monthly_data[month]['expenses']
                if income > 0:
                    savings_rate = ((income - expenses) / income) * 100
                    savings_rates.append(savings_rate)

            if savings_rates:
                avg_savings_rate = np.mean(savings_rates)
                insights.append({
                    'type': 'savings_rate',
                    'title': 'Savings Performance',
                    'average_rate': round(avg_savings_rate, 1),
                    'status': 'excellent' if avg_savings_rate > 20 else 'good' if avg_savings_rate > 10 else 'needs_improvement'
                })

                # Recommendations based on savings rate
                if avg_savings_rate < 10:
                    recommendations.append({
                        'priority': 'high',
                        'title': 'Increase Your Savings Rate',
                        'description': f'Your average savings rate is {avg_savings_rate:.1f}%. Aim for at least 20%.',
                        'potential_savings': round(current_balance * 0.1, 2),
                        'action': 'Set up automatic transfers to savings account'
                    })
                elif avg_savings_rate > 20:
                    recommendations.append({
                        'priority': 'medium',
                        'title': 'Investment Opportunity',
                        'description': f'Great job! You\'re saving {avg_savings_rate:.1f}%. Consider investing your surplus.',
                        'potential_gains': round(current_balance * 0.07, 2),  # 7% annual return estimate
                        'action': 'Explore low-risk investment options'
                    })

        # 5. Unusual pattern detection
        if len(transactions) > 10:
            recent_txns = sorted(transactions, key=lambda x: x.get('timestamp', ''), reverse=True)[:10]
            amounts = [abs(float(txn.get('amount', 0))) for txn in recent_txns]

            avg_amount = np.mean(amounts)
            for txn in recent_txns[:3]:
                amount = abs(float(txn.get('amount', 0)))
                if amount > avg_amount * 3:
                    insights.append({
                        'type': 'unusual_spending',
                        'title': 'Large Transaction Detected',
                        'amount': round(amount, 2),
                        'category': txn.get('category', 'uncategorized'),
                        'timestamp': txn.get('timestamp')
                    })

        # 6. Bill optimization opportunities
        recurring_categories = ['utilities', 'subscriptions', 'insurance']
        for category in recurring_categories:
            if category in category_spending and category_spending[category] > 100:
                recommendations.append({
                    'priority': 'medium',
                    'title': f'Review {category.title()} Bills',
                    'description': f'You spend ${category_spending[category]:.2f}/month on {category}.',
                    'potential_savings': round(category_spending[category] * 0.15, 2),
                    'action': f'Compare providers and negotiate better rates for {category}'
                })

        return {
            'user_id': user_id,
            'current_balance': round(current_balance, 2),
            'insights': insights,
            'predictions': predictions,
            'recommendations': sorted(recommendations, key=lambda x: 0 if x['priority'] == 'high' else 1),
            'analysis_period': {
                'transactions_analyzed': len(transactions),
                'months_of_data': len(monthly_data)
            }
        }

    def generate_personalized_advice(
        self,
        user_id: str,
        age: Optional[int] = None,
        income_level: Optional[str] = None,
        financial_goals: Optional[List[str]] = None
    ) -> Dict[str, Any]:
        """
        Generate personalized financial advice based on user profile and goals
        """
        analytics = self.user_analytics[user_id]
        advice = []

        # Age-based recommendations
        if age:
            if age < 30:
                advice.append({
                    'category': 'long_term_planning',
                    'title': 'Start Investing Early',
                    'description': 'In your 20s, time is your greatest asset. Start investing even small amounts.',
                    'recommended_action': 'Allocate 15-20% of income to retirement accounts',
                    'priority': 'high'
                })
                advice.append({
                    'category': 'emergency_fund',
                    'title': 'Build Emergency Fund',
                    'description': 'Aim for 3-6 months of expenses in liquid savings.',
                    'recommended_action': 'Save $500/month until target is reached',
                    'priority': 'high'
                })
            elif age < 50:
                advice.append({
                    'category': 'wealth_building',
                    'title': 'Maximize Retirement Contributions',
                    'description': 'Peak earning years - maximize tax-advantaged accounts.',
                    'recommended_action': 'Max out 401(k) and consider backdoor Roth IRA',
                    'priority': 'high'
                })
            else:
                advice.append({
                    'category': 'retirement_planning',
                    'title': 'Review Retirement Readiness',
                    'description': 'Assess if your savings will support your desired lifestyle.',
                    'recommended_action': 'Consult with financial advisor for retirement income planning',
                    'priority': 'high'
                })

        # Goal-based recommendations
        if financial_goals:
            for goal in financial_goals:
                if goal.lower() == 'house':
                    advice.append({
                        'category': 'home_purchase',
                        'title': 'Home Down Payment Strategy',
                        'description': 'Save 20% down payment to avoid PMI.',
                        'recommended_action': 'Open high-yield savings account for down payment',
                        'priority': 'high',
                        'timeline': '3-5 years'
                    })
                elif goal.lower() == 'education':
                    advice.append({
                        'category': 'education_savings',
                        'title': 'Education Funding',
                        'description': 'Consider 529 plan for tax-advantaged education savings.',
                        'recommended_action': 'Start with $200/month into 529 plan',
                        'priority': 'medium',
                        'timeline': '10+ years'
                    })
                elif goal.lower() == 'retirement':
                    advice.append({
                        'category': 'retirement',
                        'title': 'Retirement Planning',
                        'description': 'Diversify investments across stocks, bonds, and real estate.',
                        'recommended_action': 'Rebalance portfolio quarterly',
                        'priority': 'high',
                        'timeline': 'long-term'
                    })

        # Spending-based advice
        if analytics['spending_by_category']:
            total_spending = sum(analytics['spending_by_category'].values())

            # Dining out
            if analytics['spending_by_category'].get('dining', 0) > total_spending * 0.15:
                advice.append({
                    'category': 'expense_reduction',
                    'title': 'Reduce Dining Expenses',
                    'description': 'Dining represents a large portion of your spending.',
                    'recommended_action': 'Meal prep 3 times per week to save ~$200/month',
                    'priority': 'medium'
                })

            # Entertainment/subscriptions
            if analytics['spending_by_category'].get('subscriptions', 0) > 100:
                advice.append({
                    'category': 'expense_reduction',
                    'title': 'Review Subscriptions',
                    'description': 'Multiple subscriptions add up quickly.',
                    'recommended_action': 'Audit all subscriptions and cancel unused ones',
                    'priority': 'medium'
                })

        # General best practices
        advice.append({
            'category': 'financial_health',
            'title': 'Regular Financial Reviews',
            'description': 'Review your finances monthly to stay on track.',
            'recommended_action': 'Set up monthly budget review reminders',
            'priority': 'low'
        })

        return {
            'user_id': user_id,
            'personalized_advice': sorted(advice, key=lambda x: 0 if x['priority'] == 'high' else 1 if x['priority'] == 'medium' else 2),
            'total_recommendations': len(advice)
        }

    def predict_future_balance(
        self,
        user_id: str,
        current_balance: float,
        months_ahead: int = 6
    ) -> Dict[str, Any]:
        """
        Predict future account balance based on historical patterns
        """
        analytics = self.user_analytics[user_id]

        if not analytics.get('monthly_spending'):
            return {
                'error': 'Insufficient data for prediction',
                'current_balance': current_balance
            }

        # Calculate average monthly net change
        monthly_changes = []
        for month, data in analytics.get('monthly_spending', {}).items():
            net_change = data.get('income', 0) - data.get('expenses', 0)
            monthly_changes.append(net_change)

        if not monthly_changes:
            return {
                'error': 'No monthly data available',
                'current_balance': current_balance
            }

        avg_monthly_change = np.mean(monthly_changes)
        std_monthly_change = np.std(monthly_changes) if len(monthly_changes) > 1 else abs(avg_monthly_change * 0.3)

        predictions = []
        balance = current_balance

        for month in range(1, months_ahead + 1):
            # Add some variance to prediction
            predicted_change = avg_monthly_change + np.random.normal(0, std_monthly_change * 0.3)
            balance += predicted_change

            predictions.append({
                'month': month,
                'predicted_balance': round(max(0, balance), 2),
                'monthly_change': round(predicted_change, 2),
                'confidence': 'high' if month <= 3 else 'medium' if month <= 6 else 'low'
            })

        # Generate warnings
        warnings = []
        if any(p['predicted_balance'] < current_balance * 0.5 for p in predictions):
            warnings.append({
                'severity': 'high',
                'message': 'Predicted significant balance decrease',
                'recommendation': 'Review spending patterns and increase income or reduce expenses'
            })

        return {
            'user_id': user_id,
            'current_balance': round(current_balance, 2),
            'average_monthly_change': round(avg_monthly_change, 2),
            'predictions': predictions,
            'warnings': warnings
        }


# Initialize MCP Server
app = Server("banking-insights-analytics")
insights_engine = InsightsAnalyticsEngine()


@app.list_tools()
async def list_tools() -> list[Tool]:
    """List available insights and analytics tools"""
    return [
        Tool(
            name="analyze_spending_patterns",
            description="Analyze user's spending patterns and generate personalized insights, predictions, and recommendations for financial improvement.",
            inputSchema={
                "type": "object",
                "properties": {
                    "user_id": {"type": "string", "description": "User ID"},
                    "transactions": {
                        "type": "array",
                        "description": "List of user transactions",
                        "items": {
                            "type": "object",
                            "properties": {
                                "amount": {"type": "number"},
                                "type": {"type": "string"},
                                "category": {"type": "string"},
                                "timestamp": {"type": "string"}
                            }
                        }
                    },
                    "current_balance": {"type": "number", "description": "Current account balance"}
                },
                "required": ["user_id", "transactions", "current_balance"]
            }
        ),
        Tool(
            name="generate_personalized_advice",
            description="Generate personalized financial advice based on user profile, age, income level, and financial goals.",
            inputSchema={
                "type": "object",
                "properties": {
                    "user_id": {"type": "string", "description": "User ID"},
                    "age": {"type": "number", "description": "User's age (optional)"},
                    "income_level": {
                        "type": "string",
                        "enum": ["low", "medium", "high"],
                        "description": "Income level (optional)"
                    },
                    "financial_goals": {
                        "type": "array",
                        "description": "List of financial goals (optional)",
                        "items": {"type": "string"}
                    }
                },
                "required": ["user_id"]
            }
        ),
        Tool(
            name="predict_future_balance",
            description="Predict future account balance based on historical spending and income patterns. Shows month-by-month projections.",
            inputSchema={
                "type": "object",
                "properties": {
                    "user_id": {"type": "string", "description": "User ID"},
                    "current_balance": {"type": "number", "description": "Current account balance"},
                    "months_ahead": {
                        "type": "number",
                        "description": "Number of months to predict (default: 6)",
                        "default": 6
                    }
                },
                "required": ["user_id", "current_balance"]
            }
        ),
        Tool(
            name="get_savings_opportunities",
            description="Identify specific opportunities to save money based on spending patterns and suggest actionable steps.",
            inputSchema={
                "type": "object",
                "properties": {
                    "user_id": {"type": "string", "description": "User ID"},
                    "spending_data": {
                        "type": "object",
                        "description": "Category-wise spending data",
                        "additionalProperties": {"type": "number"}
                    }
                },
                "required": ["user_id", "spending_data"]
            }
        )
    ]


@app.call_tool()
async def call_tool(name: str, arguments: Any) -> list[TextContent]:
    """Handle tool calls"""

    if name == "analyze_spending_patterns":
        user_id = arguments["user_id"]
        transactions = arguments["transactions"]
        current_balance = float(arguments["current_balance"])

        result = insights_engine.analyze_spending_patterns(
            user_id=user_id,
            transactions=transactions,
            current_balance=current_balance
        )

        return [TextContent(
            type="text",
            text=json.dumps(result, indent=2)
        )]

    elif name == "generate_personalized_advice":
        user_id = arguments["user_id"]
        age = arguments.get("age")
        income_level = arguments.get("income_level")
        financial_goals = arguments.get("financial_goals", [])

        result = insights_engine.generate_personalized_advice(
            user_id=user_id,
            age=age,
            income_level=income_level,
            financial_goals=financial_goals
        )

        return [TextContent(
            type="text",
            text=json.dumps(result, indent=2)
        )]

    elif name == "predict_future_balance":
        user_id = arguments["user_id"]
        current_balance = float(arguments["current_balance"])
        months_ahead = arguments.get("months_ahead", 6)

        result = insights_engine.predict_future_balance(
            user_id=user_id,
            current_balance=current_balance,
            months_ahead=months_ahead
        )

        return [TextContent(
            type="text",
            text=json.dumps(result, indent=2)
        )]

    elif name == "get_savings_opportunities":
        user_id = arguments["user_id"]
        spending_data = arguments["spending_data"]

        opportunities = []
        total_spending = sum(spending_data.values())

        for category, amount in spending_data.items():
            percentage = (amount / total_spending) * 100 if total_spending > 0 else 0

            if percentage > 20:
                opportunities.append({
                    'category': category,
                    'current_spending': round(amount, 2),
                    'percentage_of_total': round(percentage, 1),
                    'potential_savings': round(amount * 0.2, 2),
                    'recommendation': f'Reduce {category} spending by 20%',
                    'impact': 'high'
                })

        result = {
            'user_id': user_id,
            'total_potential_savings': round(sum(opp['potential_savings'] for opp in opportunities), 2),
            'opportunities': sorted(opportunities, key=lambda x: x['potential_savings'], reverse=True)
        }

        return [TextContent(
            type="text",
            text=json.dumps(result, indent=2)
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
