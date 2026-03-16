import React, { useEffect } from 'react';
import { useNavigate } from 'react-router-dom';

const AcceptableUsePolicy = () => {
  const navigate = useNavigate();

  useEffect(() => {
    window.scrollTo(0, 0);
  }, []);

  return (
    <div style={{
      minHeight: '100vh',
      backgroundColor: '#0a0a0a',
      color: '#fff',
      animation: 'fadeInPage 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
    }}>
      {/* Header */}
      <header style={{
        backgroundColor: '#0a0a0a',
        borderBottom: '1px solid #1a1a1a',
        padding: '30px 60px',
        position: 'sticky',
        top: 0,
        zIndex: 100,
        backdropFilter: 'blur(20px)'
      }}>
        <div style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          maxWidth: '1600px',
          margin: '0 auto'
        }}>
          <h1 style={{
            fontSize: '32px',
            fontWeight: '900',
            color: '#00ff88',
            textTransform: 'uppercase',
            letterSpacing: '3px',
            margin: 0,
            cursor: 'pointer'
          }}
          onClick={() => navigate('/dashboard')}
          >
            BANKING-SYSTEM
          </h1>
          <button
            onClick={() => navigate('/dashboard')}
            style={{
              backgroundColor: 'transparent',
              border: '2px solid #00ff88',
              color: '#00ff88',
              padding: '12px 24px',
              fontSize: '12px',
              fontWeight: '900',
              letterSpacing: '2px',
              textTransform: 'uppercase',
              cursor: 'pointer',
              transition: 'all 0.3s cubic-bezier(0.4, 0, 0.2, 1)'
            }}
            onMouseEnter={(e) => {
              e.target.style.backgroundColor = '#00ff88';
              e.target.style.color = '#0a0a0a';
            }}
            onMouseLeave={(e) => {
              e.target.style.backgroundColor = 'transparent';
              e.target.style.color = '#00ff88';
            }}
          >
            BACK TO DASHBOARD
          </button>
        </div>
      </header>

      {/* Content */}
      <div style={{
        maxWidth: '1200px',
        margin: '0 auto',
        padding: '80px 60px'
      }}>
        <h1 style={{
          fontSize: 'clamp(3.6rem, 8.25rem, 8.25rem)',
          fontWeight: '900',
          textTransform: 'uppercase',
          letterSpacing: '-0.1875rem',
          lineHeight: '83%',
          marginBottom: '40px',
          color: '#fff',
          animation: 'fadeInUp 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
        }}>
          ACCEPTABLE USE POLICY
        </h1>

        <p style={{
          fontSize: '1rem',
          color: '#888',
          letterSpacing: '0.05rem',
          marginBottom: '80px',
          fontWeight: '500',
          lineHeight: '1.3'
        }}>
          Last Updated: January 2025
        </p>

        <div style={{
          fontSize: '1rem',
          lineHeight: '1.6',
          color: '#ccc'
        }}>
          <section style={{ marginBottom: '60px' }}>
            <h2 style={{
              fontSize: '2.25rem',
              fontWeight: '660',
              textTransform: 'uppercase',
              letterSpacing: '-0.05rem',
              lineHeight: '90.6%',
              color: '#00ff88',
              marginBottom: '24px',
              transition: 'all 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
            }}>
              1. PURPOSE
            </h2>
            <p style={{ marginBottom: '20px' }}>
              This Acceptable Use Policy ("Policy") governs your use of Banking-System's services and infrastructure.
              The purpose of this Policy is to protect Banking-System, its customers, and the broader Internet community
              from irresponsible or illegal activities.
            </p>
          </section>

          <section style={{ marginBottom: '60px' }}>
            <h2 style={{
              fontSize: '2.25rem',
              fontWeight: '660',
              textTransform: 'uppercase',
              letterSpacing: '-0.05rem',
              lineHeight: '90.6%',
              color: '#00ff88',
              marginBottom: '24px',
              transition: 'all 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
            }}>
              2. PROHIBITED ACTIVITIES
            </h2>
            <p style={{ marginBottom: '20px' }}>
              You may not use our services for any illegal, harmful, or fraudulent activities, including but not limited to:
            </p>
            <ul style={{
              listStyle: 'none',
              padding: 0,
              margin: '20px 0'
            }}>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Fraudulent financial transactions or money laundering
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Unauthorized access to systems, networks, or data
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Distribution of malware, viruses, or other harmful code
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Harassment, threats, or abusive behavior toward other users
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Spamming or unsolicited commercial communications
              </li>
            </ul>
          </section>

          <section style={{ marginBottom: '60px' }}>
            <h2 style={{
              fontSize: '2.25rem',
              fontWeight: '660',
              textTransform: 'uppercase',
              letterSpacing: '-0.05rem',
              lineHeight: '90.6%',
              color: '#00ff88',
              marginBottom: '24px',
              transition: 'all 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
            }}>
              3. SECURITY REQUIREMENTS
            </h2>
            <p style={{ marginBottom: '20px' }}>
              Users must maintain the security of their accounts and comply with the following requirements:
            </p>
            <ul style={{
              listStyle: 'none',
              padding: 0,
              margin: '20px 0'
            }}>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Use strong, unique passwords or biometric authentication
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Never share account credentials with unauthorized parties
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Report any suspected security breaches immediately
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Keep contact information current for security notifications
              </li>
            </ul>
          </section>

          <section style={{ marginBottom: '60px' }}>
            <h2 style={{
              fontSize: '2.25rem',
              fontWeight: '660',
              textTransform: 'uppercase',
              letterSpacing: '-0.05rem',
              lineHeight: '90.6%',
              color: '#00ff88',
              marginBottom: '24px',
              transition: 'all 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
            }}>
              4. RESOURCE USAGE
            </h2>
            <p style={{ marginBottom: '20px' }}>
              Users must use platform resources responsibly and not engage in activities that:
            </p>
            <ul style={{
              listStyle: 'none',
              padding: 0,
              margin: '20px 0'
            }}>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Consume excessive bandwidth or server resources
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Interfere with other users' access to the platform
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Attempt to circumvent usage limits or quotas
              </li>
            </ul>
          </section>

          <section style={{ marginBottom: '60px' }}>
            <h2 style={{
              fontSize: '2.25rem',
              fontWeight: '660',
              textTransform: 'uppercase',
              letterSpacing: '-0.05rem',
              lineHeight: '90.6%',
              color: '#00ff88',
              marginBottom: '24px',
              transition: 'all 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
            }}>
              5. COMPLIANCE AND MONITORING
            </h2>
            <p style={{ marginBottom: '20px' }}>
              Banking-System reserves the right to monitor usage of its services to ensure compliance with this Policy.
              We may investigate potential violations and cooperate with law enforcement when necessary. Activities that
              may be subject to monitoring include:
            </p>
            <ul style={{
              listStyle: 'none',
              padding: 0,
              margin: '20px 0'
            }}>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Transaction patterns and volumes
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Login attempts and access patterns
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                System resource usage and performance metrics
              </li>
            </ul>
          </section>

          <section style={{ marginBottom: '60px' }}>
            <h2 style={{
              fontSize: '2.25rem',
              fontWeight: '660',
              textTransform: 'uppercase',
              letterSpacing: '-0.05rem',
              lineHeight: '90.6%',
              color: '#00ff88',
              marginBottom: '24px',
              transition: 'all 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
            }}>
              6. VIOLATIONS AND ENFORCEMENT
            </h2>
            <p style={{ marginBottom: '20px' }}>
              Violations of this Policy may result in:
            </p>
            <ul style={{
              listStyle: 'none',
              padding: 0,
              margin: '20px 0'
            }}>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Warning or temporary suspension of services
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Permanent termination of account access
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Legal action and cooperation with law enforcement
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Financial liability for damages caused
              </li>
            </ul>
          </section>

          <section style={{ marginBottom: '60px' }}>
            <h2 style={{
              fontSize: '2.25rem',
              fontWeight: '660',
              textTransform: 'uppercase',
              letterSpacing: '-0.05rem',
              lineHeight: '90.6%',
              color: '#00ff88',
              marginBottom: '24px',
              transition: 'all 0.75s cubic-bezier(0.65, 0.05, 0, 1)'
            }}>
              7. REPORTING VIOLATIONS
            </h2>
            <p style={{ marginBottom: '20px' }}>
              If you become aware of any violation of this Policy, please report it immediately:
            </p>
            <div style={{
              padding: '30px',
              backgroundColor: '#0f0f0f',
              border: '2px solid #1a1a1a',
              marginTop: '20px'
            }}>
              <p style={{ margin: '10px 0', color: '#00ff88' }}>
                Email: abuse@banking-system.com
              </p>
              <p style={{ margin: '10px 0', color: '#00ff88' }}>
                Security Hotline: +1 (800) 555-SAFE
              </p>
            </div>
          </section>
        </div>
      </div>

      {/* Footer */}
      <footer style={{
        padding: '60px 0',
        borderTop: '1px solid #1a1a1a',
        backgroundColor: '#0a0a0a'
      }}>
        <div style={{
          maxWidth: '1600px',
          margin: '0 auto',
          padding: '0 60px',
          textAlign: 'center'
        }}>
          <div style={{
            marginBottom: '30px',
            fontSize: '14px',
            color: '#666',
            letterSpacing: '2px',
            textTransform: 'uppercase'
          }}>
            © 2025 BANKING-SYSTEM. ALL RIGHTS RESERVED
          </div>
        </div>
      </footer>

      <style>{`
        @keyframes fadeInPage {
          from { opacity: 0; transform: translateY(20px); }
          to { opacity: 1; transform: translateY(0); }
        }
        @keyframes fadeInUp {
          from { opacity: 0; transform: translateY(40px); }
          to { opacity: 1; transform: translateY(0); }
        }
      `}</style>
    </div>
  );
};

export default AcceptableUsePolicy;
