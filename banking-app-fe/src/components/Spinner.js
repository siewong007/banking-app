import React from 'react';
import './Spinner.css';

const Spinner = ({ fullScreen = false, size = 'medium', message = '' }) => {
  const sizeClass = `spinner-${size}`;

  if (fullScreen) {
    return (
      <div className="spinner-overlay">
        <div className="spinner-content">
          <div className={`spinner-wrapper ${sizeClass}`}>
            <div className="spinner-bank-icon">
              <svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
                {/* Bank building icon */}
                <g className="bank-icon">
                  {/* Roof/Triangle top */}
                  <path
                    d="M50 15 L90 35 L10 35 Z"
                    className="bank-roof"
                  />
                  {/* Pillars */}
                  <rect x="20" y="40" width="8" height="35" className="bank-pillar" />
                  <rect x="36" y="40" width="8" height="35" className="bank-pillar" />
                  <rect x="52" y="40" width="8" height="35" className="bank-pillar" />
                  <rect x="68" y="40" width="8" height="35" className="bank-pillar" />
                  {/* Base */}
                  <rect x="10" y="75" width="80" height="8" className="bank-base" />
                  {/* Foundation */}
                  <rect x="5" y="83" width="90" height="5" className="bank-foundation" />
                </g>
                {/* Rotating circle indicator */}
                <circle
                  cx="50"
                  cy="50"
                  r="45"
                  className="spinner-circle"
                  fill="none"
                  strokeWidth="2"
                  strokeDasharray="283"
                  strokeDashoffset="75"
                />
              </svg>
            </div>
          </div>
          {message && <p className="spinner-message">{message}</p>}
        </div>
      </div>
    );
  }

  return (
    <div className={`spinner-wrapper ${sizeClass}`}>
      <div className="spinner-bank-icon">
        <svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
          {/* Bank building icon */}
          <g className="bank-icon">
            {/* Roof/Triangle top */}
            <path
              d="M50 15 L90 35 L10 35 Z"
              className="bank-roof"
            />
            {/* Pillars */}
            <rect x="20" y="40" width="8" height="35" className="bank-pillar" />
            <rect x="36" y="40" width="8" height="35" className="bank-pillar" />
            <rect x="52" y="40" width="8" height="35" className="bank-pillar" />
            <rect x="68" y="40" width="8" height="35" className="bank-pillar" />
            {/* Base */}
            <rect x="10" y="75" width="80" height="8" className="bank-base" />
            {/* Foundation */}
            <rect x="5" y="83" width="90" height="5" className="bank-foundation" />
          </g>
          {/* Rotating circle indicator */}
          <circle
            cx="50"
            cy="50"
            r="45"
            className="spinner-circle"
            fill="none"
            strokeWidth="2"
            strokeDasharray="283"
            strokeDashoffset="75"
          />
        </svg>
      </div>
      {message && <p className="spinner-message">{message}</p>}
    </div>
  );
};

export default Spinner;
