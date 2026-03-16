import React, { useState, useEffect } from 'react';
import { useWebSocket } from '../contexts/WebSocketContext';
import { api } from '../api/client';
import './StockMarket.css';

// Mock MCP tool calls - in a real implementation, these would use actual MCP tools
const mockGetStockChart = async (symbol, period) => {
  // Simulate API call delay
  await new Promise(resolve => setTimeout(resolve, 1000));
  return generateChartData(symbol, period);
};

const mockGetStockBenchmarks = async (symbol) => {
  await new Promise(resolve => setTimeout(resolve, 800));
  return generateBenchmarkData(symbol);
};

const mockGetCompanyAnalysis = async (symbol) => {
  await new Promise(resolve => setTimeout(resolve, 1200));
  return generateCompanyData(symbol);
};

function generateChartData(symbol, period) {
  const now = Date.now();
  const periods = { '1D': 24, '1W': 7, '1M': 30, '3M': 90, '1Y': 365 };
  const dataPoints = periods[period] || 30;
  const chart = [];
  let currentPrice = Math.random() * 500 + 50;

  for (let i = 0; i < dataPoints; i++) {
    const change = (Math.random() - 0.5) * 10;
    currentPrice = Math.max(currentPrice + change, 10);
    chart.push({
      timestamp: now - (dataPoints - i) * 60 * 60 * 1000,
      price: currentPrice,
      volume: Math.floor(Math.random() * 1000000 + 500000)
    });
  }

  return {
    symbol,
    period,
    data: chart,
    metadata: {
      startPrice: chart[0].price,
      endPrice: chart[chart.length - 1].price,
      high: Math.max(...chart.map(d => d.price)),
      low: Math.min(...chart.map(d => d.price))
    }
  };
}

function generateBenchmarkData(symbol) {
  return {
    symbol,
    benchmarks: ['SP500', 'NASDAQ', 'Sector'].map(name => ({
      name,
      value: Math.random() * 1000 + 2000,
      change: (Math.random() - 0.5) * 100,
      changePercent: (Math.random() - 0.5) * 10
    }))
  };
}

function generateCompanyData(symbol) {
  return {
    symbol,
    company: {
      name: symbol === 'AAPL' ? 'Apple Inc.' : symbol === 'MSFT' ? 'Microsoft Corporation' : 'Sample Corp',
      sector: 'Technology',
      industry: 'Software',
      employees: Math.floor(Math.random() * 500000 + 50000)
    },
    financials: {
      revenue: { current: Math.floor(Math.random() * 500000000000 + 100000000000) },
      profit: { current: Math.floor(Math.random() * 100000000000 + 10000000000) }
    }
  };
}

const StockMarket = () => {
  const { messages, isConnected } = useWebSocket();
  const [stocks, setStocks] = useState({});
  const [selectedStock, setSelectedStock] = useState(null);
  const [searchQuery, setSearchQuery] = useState('');
  const [chartData, setChartData] = useState(null);
  const [benchmarkData, setBenchmarkData] = useState(null);
  const [analysisData, setAnalysisData] = useState(null);
  const [loadingMCP, setLoadingMCP] = useState(false);
  const [selectedPeriod, setSelectedPeriod] = useState('1M');
  const [marketOverview, setMarketOverview] = useState(null);
  const [searchResults, setSearchResults] = useState([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  // Default symbols to display
  const defaultSymbols = ['AAPL', 'GOOGL', 'MSFT', 'AMZN', 'TSLA', 'META', 'NVDA', 'NFLX'];

  // Fetch initial data
  useEffect(() => {
    const fetchInitialData = async () => {
      setLoading(true);
      setError(null);
      try {
        console.log('Fetching stock market data...');
        const [overviewData, stocksData] = await Promise.all([
          api.stocks.getMarketOverview(),
          api.stocks.getQuotes(defaultSymbols)
        ]);

        console.log('Overview data:', overviewData);
        console.log('Stocks data:', stocksData);

        setMarketOverview(overviewData.data.data);

        const stocksArray = stocksData.data.data || stocksData.data;
        console.log('Processed stocks array:', stocksArray);

        if (stocksArray && Array.isArray(stocksArray)) {
          const stocksMap = {};
          stocksArray.forEach(stock => {
            stocksMap[stock.symbol] = stock;
          });
          console.log('Stocks map:', stocksMap);
          setStocks(stocksMap);
        }
      } catch (err) {
        console.error('Error fetching stock market data:', err);
        setError(err.message || 'Failed to load market data');
      } finally {
        setLoading(false);
      }
    };

    fetchInitialData();
  }, []);

  // Listen for WebSocket stock updates
  useEffect(() => {
    const latestMessage = messages[messages.length - 1];

    if (latestMessage && latestMessage.type === 'stock_update') {
      const { symbol, price, change, change_percent, volume, timestamp } = latestMessage;

      setStocks(prev => ({
        ...prev,
        [symbol]: {
          ...prev[symbol],
          symbol,
          price,
          change,
          change_percent,
          volume,
          timestamp,
        }
      }));
    }
  }, [messages]);

  // Handle stock search
  const handleSearch = async (query) => {
    if (!query || query.length < 2) {
      setSearchResults([]);
      return;
    }

    try {
      const response = await api.stocks.searchStocks(query);
      setSearchResults(response.data.data || response.data || []);
    } catch (err) {
      console.error('Search failed:', err);
      setSearchResults([]);
    }
  };

  // Handle stock selection
  const handleSelectStock = async (symbol) => {
    if (selectedStock && selectedStock.symbol === symbol) {
      setSelectedStock(null);
    } else {
      try {
        const response = await api.stocks.getQuote(symbol);
        setSelectedStock(response.data.data || response.data);
      } catch (err) {
        console.error('Failed to fetch stock details:', err);
      }
    }
  };

  // Format currency
  const formatCurrency = (value) => {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: 'USD',
    }).format(value);
  };

  // Format number with commas
  const formatNumber = (value) => {
    return new Intl.NumberFormat('en-US').format(value);
  };

  // Format percentage
  const formatPercent = (value) => {
    return `${value >= 0 ? '+' : ''}${value.toFixed(2)}%`;
  };

  // MCP Tool handlers
  const handleGetChart = async () => {
    if (!selectedStock?.symbol) return;
    setLoadingMCP(true);
    try {
      const data = await mockGetStockChart(selectedStock.symbol, selectedPeriod);
      setChartData(data);
    } catch (error) {
      console.error('Failed to get chart data:', error);
    } finally {
      setLoadingMCP(false);
    }
  };

  const handleGetBenchmarks = async () => {
    if (!selectedStock?.symbol) return;
    setLoadingMCP(true);
    try {
      const data = await mockGetStockBenchmarks(selectedStock.symbol);
      setBenchmarkData(data);
    } catch (error) {
      console.error('Failed to get benchmark data:', error);
    } finally {
      setLoadingMCP(false);
    }
  };

  const handleGetAnalysis = async () => {
    if (!selectedStock?.symbol) return;
    setLoadingMCP(true);
    try {
      const data = await mockGetCompanyAnalysis(selectedStock.symbol);
      setAnalysisData(data);
    } catch (error) {
      console.error('Failed to get analysis data:', error);
    } finally {
      setLoadingMCP(false);
    }
  };

  const clearMCPData = () => {
    setChartData(null);
    setBenchmarkData(null);
    setAnalysisData(null);
  };

  if (loading) {
    return (
      <div className="stock-market-container">
        <div className="loading-spinner">
          <div className="spinner"></div>
          <p>Loading market data...</p>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="stock-market-container">
        <div className="error-message">
          <p>{error}</p>
          <button onClick={() => window.location.reload()}>Retry</button>
        </div>
      </div>
    );
  }

  return (
    <div className="stock-market-container">
      {/* Header */}
      <div className="market-header">
        <h1>Stock Market</h1>
      </div>

      {/* Market Overview */}
      {marketOverview && (
        <div className="market-overview">
          <h2>Market Indices</h2>
          <div className="indices-grid">
            {marketOverview?.indices && Object.entries(marketOverview.indices).map(([name, data]) => (
              <div key={name} className="index-card">
                <div className="index-name">{name}</div>
                <div className="index-value">{formatCurrency(data.value)}</div>
                <div className={`index-change ${data.change >= 0 ? 'positive' : 'negative'}`}>
                  {formatPercent(data.change_percent)}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Search Bar */}
      <div className="search-container">
        <input
          type="text"
          className="search-input"
          placeholder="Search stocks..."
          value={searchQuery}
          onChange={(e) => {
            setSearchQuery(e.target.value);
            handleSearch(e.target.value);
          }}
        />
        {searchResults && searchResults.length > 0 && (
          <div className="search-results">
            {searchResults.map((result) => (
              <div
                key={result.symbol}
                className="search-result-item"
                onClick={() => {
                  handleSelectStock(result.symbol);
                  setSearchQuery('');
                }}
              >
                <div className="result-symbol">{result.symbol}</div>
                <div className="result-name">{result.name}</div>
                <div className="result-exchange">{result.exchange}</div>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Selected Stock Details */}
      {selectedStock && (
        <div className="stock-details-modal" onClick={() => setSelectedStock(null)}>
          <div className="stock-details-content" onClick={(e) => e.stopPropagation()}>
            <button className="close-button" onClick={() => setSelectedStock(null)}>×</button>
            <h2>{selectedStock.symbol} - {selectedStock.name}</h2>
            <div className="details-grid">
              <div className="detail-item">
                <span className="detail-label">Price</span>
                <span className="detail-value">{formatCurrency(selectedStock.price)}</span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Change</span>
                <span className={`detail-value ${selectedStock.change >= 0 ? 'positive' : 'negative'}`}>
                  {formatCurrency(selectedStock.change)} ({formatPercent(selectedStock.change_percent)})
                </span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Volume</span>
                <span className="detail-value">{formatNumber(selectedStock.volume)}</span>
              </div>
              {selectedStock.market_cap && (
                <div className="detail-item">
                  <span className="detail-label">Market Cap</span>
                  <span className="detail-value">{formatCurrency(selectedStock.market_cap)}</span>
                </div>
              )}
              {selectedStock.pe_ratio && (
                <div className="detail-item">
                  <span className="detail-label">P/E Ratio</span>
                  <span className="detail-value">{selectedStock.pe_ratio.toFixed(2)}</span>
                </div>
              )}
              {selectedStock.week_52_high && (
                <div className="detail-item">
                  <span className="detail-label">52 Week High</span>
                  <span className="detail-value">{formatCurrency(selectedStock.week_52_high)}</span>
                </div>
              )}
              {selectedStock.week_52_low && (
                <div className="detail-item">
                  <span className="detail-label">52 Week Low</span>
                  <span className="detail-value">{formatCurrency(selectedStock.week_52_low)}</span>
                </div>
              )}
            </div>

            {/* MCP-Powered Financial Analysis Tools */}
            <div className="mcp-tools-section">
              <h3>Advanced Analysis Tools</h3>
              <div className="mcp-tools-grid">
                <button
                  className="mcp-tool-button"
                  onClick={handleGetChart}
                  disabled={loadingMCP}
                >
                  📊 Get Chart Data
                </button>
                <button
                  className="mcp-tool-button"
                  onClick={handleGetBenchmarks}
                  disabled={loadingMCP}
                >
                  🏆 Compare Benchmarks
                </button>
                <button
                  className="mcp-tool-button"
                  onClick={handleGetAnalysis}
                  disabled={loadingMCP}
                >
                  📈 Company Analysis
                </button>
                <button
                  className="mcp-tool-button secondary"
                  onClick={clearMCPData}
                  disabled={!chartData && !benchmarkData && !analysisData}
                >
                  🗑️ Clear Results
                </button>
              </div>

              {loadingMCP && (
                <div className="mcp-loading">
                  <div className="spinner"></div>
                  <span>Analyzing with MCP tools...</span>
                </div>
              )}

              {/* Chart Data Display */}
              {chartData && (
                <div className="mcp-result-card">
                  <h4>📊 Price Chart - {chartData.period} Period</h4>
                  <div className="chart-metadata">
                    <span>High: {formatCurrency(chartData.metadata.high)}</span>
                    <span>Low: {formatCurrency(chartData.metadata.low)}</span>
                    <span>Start: {formatCurrency(chartData.metadata.startPrice)}</span>
                    <span>End: {formatCurrency(chartData.metadata.endPrice)}</span>
                  </div>
                  <div className="chart-placeholder">
                    <div className="chart-bar" style={{ height: '60px' }}></div>
                    <div className="chart-bar" style={{ height: '40px' }}></div>
                    <div className="chart-bar" style={{ height: '80px' }}></div>
                    <div className="chart-bar" style={{ height: '50px' }}></div>
                    <div className="chart-bar" style={{ height: '70px' }}></div>
                    <div className="chart-bar" style={{ height: '35px' }}></div>
                    <div className="chart-bar" style={{ height: '55px' }}></div>
                    <div className="chart-bar" style={{ height: '75px' }}></div>
                    <div className="chart-bar" style={{ height: '45px' }}></div>
                    <div className="chart-bar" style={{ height: '65px' }}></div>
                  </div>
                  <p>Data points: {chartData.data.length} | Avg Volume: {formatNumber(chartData.metadata.averageVolume)}</p>
                </div>
              )}

              {/* Benchmark Data Display */}
              {benchmarkData && (
                <div className="mcp-result-card">
                  <h4>🏆 Benchmark Comparison</h4>
                  <div className="benchmark-grid">
                    {benchmarkData.benchmarks.map((benchmark) => (
                      <div key={benchmark.name} className="benchmark-item">
                        <span className="benchmark-name">{benchmark.name}</span>
                        <span className="benchmark-value">{formatCurrency(benchmark.value)}</span>
                        <span className={`benchmark-change ${benchmark.changePercent >= 0 ? 'positive' : 'negative'}`}>
                          {formatPercent(benchmark.changePercent)}
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {/* Company Analysis Display */}
              {analysisData && (
                <div className="mcp-result-card">
                  <h4>📈 Company Analysis - {analysisData.symbol}</h4>
                  <div className="company-info">
                    <div className="company-details">
                      <h5>{analysisData.company.name}</h5>
                      <p><strong>Sector:</strong> {analysisData.company.sector}</p>
                      <p><strong>Industry:</strong> {analysisData.company.industry}</p>
                      <p><strong>Employees:</strong> {formatNumber(analysisData.company.employees)}</p>
                    </div>
                    <div className="financial-summary">
                      <h5>Financial Highlights</h5>
                      <p><strong>Revenue:</strong> {formatCurrency(analysisData.financials.revenue.current)}</p>
                      <p><strong>Profit:</strong> {formatCurrency(analysisData.financials.profit.current)}</p>
                    </div>
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>
      )}

      {/* Stock List */}
      <div className="stocks-list">
        <h2>Watchlist</h2>
        {Object.keys(stocks).length === 0 && (
          <div style={{ padding: '20px', textAlign: 'center', color: '#718096' }}>
            <p>No stocks to display. Check console for errors.</p>
            <p>Stocks object: {JSON.stringify(stocks)}</p>
          </div>
        )}
        <div className="stocks-grid">
          {Object.values(stocks).map((stock) => (
            <div
              key={stock.symbol}
              className="stock-card"
              onClick={() => handleSelectStock(stock.symbol)}
            >
              <div className="stock-header">
                <div className="stock-symbol">{stock.symbol}</div>
                <div className="stock-name">{stock.name}</div>
              </div>
              <div className="stock-price">{formatCurrency(stock.price)}</div>
              <div className={`stock-change ${stock.change >= 0 ? 'positive' : 'negative'}`}>
                {formatCurrency(stock.change)} ({formatPercent(stock.change_percent)})
              </div>
              <div className="stock-volume">
                Vol: {formatNumber(stock.volume)}
              </div>
              <div className="last-update">
                Updated: {new Date(stock.timestamp * 1000).toLocaleTimeString()}
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};

export default StockMarket;
