import React from 'react';

const Throbber = () => {
  return (
    <div style={{
      display: 'flex',
      flexDirection: 'column',
      justifyContent: 'center',
      alignItems: 'center',
      height: '100vh',
      backgroundColor: '#0a0a0a',
      animation: 'fadeIn 0.3s ease-in-out'
    }}>
      {/* Spinning circle throbber */}
      <div style={{
        width: '80px',
        height: '80px',
        border: '4px solid #1a1a1a',
        borderTop: '4px solid #00ff88',
        borderRadius: '50%',
        animation: 'spin 1s linear infinite'
      }}></div>

      {/* Loading text */}
      <div style={{
        marginTop: '30px',
        fontSize: '14px',
        fontWeight: '900',
        letterSpacing: '3px',
        textTransform: 'uppercase',
        color: '#00ff88',
        animation: 'pulse 1.5s ease-in-out infinite'
      }}>
        LOADING
      </div>

      <style>{`
        @keyframes spin {
          0% { transform: rotate(0deg); }
          100% { transform: rotate(360deg); }
        }

        @keyframes pulse {
          0%, 100% { opacity: 1; }
          50% { opacity: 0.4; }
        }

        @keyframes fadeIn {
          from { opacity: 0; }
          to { opacity: 1; }
        }
      `}</style>
    </div>
  );
};

export default Throbber;
