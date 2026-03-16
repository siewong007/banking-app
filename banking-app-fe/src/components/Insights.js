import React, { useState, useEffect } from 'react';
import { useAuth } from '../contexts/AuthContext';
import { apiClient } from '../api/client';
import './Insights.css';

const Insights = () => {
  const { user } = useAuth();
  const [insights, setInsights] = useState(null);
  const [loading, setLoading] = useState(true);
  const [selectedTab, setSelectedTab] = useState('overview');

  useEffect(() => {
    fetchInsights();
  }, []);

  const fetchInsights = async () => {
    try {
      setLoading(true);
      // In production, this would call the backend which calls the MCP server
      // For now, we'll use mock data
      const mockInsights = {
        user_id: user?.id,
        current_balance: 15000,
        insights: [
          {
            type: 'spending_breakdown',
            title: 'Top Spending Categories',
            data: [
              { category: 'Dining', amount: 1200, percentage: 35 },
              { category: 'Shopping', amount: 800, percentage: 23 },
              { category: 'Utilities', amount: 450, percentage: 13 }
            ]
          },
          {
            type: 'savings_rate',
            title: 'Savings Performance',
            average_rate: 18.5,
            status: 'good'
          },
          {
            type: 'prediction',
            title: 'Spending Trend Alert',
            message: 'Your spending is trending up',
            change_percentage: 12.5
          }
        ],
        predictions: {
          next_month_spending: {
            amount: 3500,
            confidence: 'medium'
          }
        },
        recommendations: [
          {
            priority: 'high',
            title: 'Reduce Dining Expenses',
            description: 'Dining represents 35% of your spending. Consider meal prepping to save money.',
            potential_savings: 240,
            action: 'Set up a weekly meal prep schedule'
          },
          {
            priority: 'medium',
            title: 'Investment Opportunity',
            description: 'You\'re saving 18.5%. Consider investing your surplus for long-term growth.',
            potential_gains: 1050,
            action: 'Explore low-risk index funds'
          }
        ]
      };

      setInsights(mockInsights);
    } catch (error) {
      console.error('Error fetching insights:', error);
    } finally {
      setLoading(false);
    }
  };

  const renderInsightCard = (insight) => {
    if (insight.type === 'spending_breakdown') {
      return (
        <div className="insight-card spending-breakdown" key={insight.title}>
          <h3>{insight.title}</h3>
          <div className="category-chart">
            {insight.data.map((item, idx) => (
              <div key={idx} className="category-item">
                <div className="category-bar-container">
                  <div
                    className="category-bar"
                    style={{ width: `${item.percentage}%` }}
                  />
                </div>
                <div className="category-info">
                  <span className="category-name">{item.category}</span>
                  <span className="category-amount">${item.amount.toFixed(2)}</span>
                  <span className="category-percentage">{item.percentage}%</span>
                </div>
              </div>
            ))}
          </div>
        </div>
      );
    }

    if (insight.type === 'savings_rate') {
      const getStatusColor = (status) => {
        switch(status) {
          case 'excellent': return '#28a745';
          case 'good': return '#17a2b8';
          case 'needs_improvement': return '#ffc107';
          default: return '#6c757d';
        }
      };

      return (
        <div className="insight-card savings-rate" key={insight.title}>
          <h3>{insight.title}</h3>
          <div className="savings-gauge">
            <div className="gauge-value" style={{ color: getStatusColor(insight.status) }}>
              {insight.average_rate}%
            </div>
            <div className="gauge-label">Average Savings Rate</div>
            <div className="gauge-status" style={{ color: getStatusColor(insight.status) }}>
              {insight.status.replace('_', ' ')}
            </div>
          </div>
        </div>
      );
    }

    if (insight.type === 'prediction') {
      return (
        <div className="insight-card prediction" key={insight.title}>
          <h3>{insight.title}</h3>
          <p className="prediction-message">{insight.message}</p>
          <div className="trend-indicator">
            <span className="trend-icon">📈</span>
            <span className="trend-value">+{insight.change_percentage}%</span>
          </div>
        </div>
      );
    }

    return null;
  };

  const renderRecommendations = () => {
    if (!insights?.recommendations) return null;

    return (
      <div className="recommendations-section">
        <h2>Personalized Recommendations</h2>
        <div className="recommendations-grid">
          {insights.recommendations.map((rec, idx) => (
            <div key={idx} className={`recommendation-card priority-${rec.priority}`}>
              <div className="recommendation-header">
                <span className={`priority-badge ${rec.priority}`}>
                  {rec.priority.toUpperCase()}
                </span>
                <h3>{rec.title}</h3>
              </div>
              <p className="recommendation-description">{rec.description}</p>
              <div className="recommendation-metrics">
                {rec.potential_savings && (
                  <div className="metric">
                    <span className="metric-label">Potential Savings</span>
                    <span className="metric-value savings">${rec.potential_savings}</span>
                  </div>
                )}
                {rec.potential_gains && (
                  <div className="metric">
                    <span className="metric-label">Potential Gains</span>
                    <span className="metric-value gains">${rec.potential_gains}</span>
                  </div>
                )}
              </div>
              <div className="recommendation-action">
                <strong>Action:</strong> {rec.action}
              </div>
            </div>
          ))}
        </div>
      </div>
    );
  };

  const renderPredictions = () => {
    if (!insights?.predictions) return null;

    return (
      <div className="predictions-section">
        <h2>Financial Predictions</h2>
        {insights.predictions.next_month_spending && (
          <div className="prediction-card">
            <h3>Next Month Spending Forecast</h3>
            <div className="forecast-amount">${insights.predictions.next_month_spending.amount}</div>
            <div className="confidence-level">
              Confidence: {insights.predictions.next_month_spending.confidence}
            </div>
          </div>
        )}
      </div>
    );
  };

  if (loading) {
    return (
      <div className="insights-container loading">
        <div className="spinner"></div>
        <p>Analyzing your financial data...</p>
      </div>
    );
  }

  return (
    <div className="insights-container">
      <header className="insights-header">
        <h1>💡 Financial Insights</h1>
        <p>AI-powered analytics and personalized recommendations</p>
      </header>

      <div className="insights-tabs">
        <button
          className={`tab ${selectedTab === 'overview' ? 'active' : ''}`}
          onClick={() => setSelectedTab('overview')}
        >
          Overview
        </button>
        <button
          className={`tab ${selectedTab === 'recommendations' ? 'active' : ''}`}
          onClick={() => setSelectedTab('recommendations')}
        >
          Recommendations
        </button>
        <button
          className={`tab ${selectedTab === 'predictions' ? 'active' : ''}`}
          onClick={() => setSelectedTab('predictions')}
        >
          Predictions
        </button>
      </div>

      <div className="insights-content">
        {selectedTab === 'overview' && (
          <div className="overview-tab">
            <div className="balance-card">
              <h2>Current Balance</h2>
              <div className="balance-amount">${insights?.current_balance?.toFixed(2)}</div>
            </div>

            <div className="insights-grid">
              {insights?.insights?.map((insight) => renderInsightCard(insight))}
            </div>
          </div>
        )}

        {selectedTab === 'recommendations' && renderRecommendations()}

        {selectedTab === 'predictions' && renderPredictions()}
      </div>

      <button className="refresh-btn" onClick={fetchInsights}>
        🔄 Refresh Insights
      </button>
    </div>
  );
};

export default Insights;
