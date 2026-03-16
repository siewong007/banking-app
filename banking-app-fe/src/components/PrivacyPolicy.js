import React, { useEffect } from 'react';
import { useNavigate } from 'react-router-dom';

const PrivacyPolicy = () => {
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
          PRIVACY POLICY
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
              1. INTRODUCTION
            </h2>
            <p style={{ marginBottom: '20px' }}>
              Welcome to Banking-System. We respect your privacy and are committed to protecting your personal data.
              This privacy policy will inform you about how we look after your personal data when you visit our platform
              and tell you about your privacy rights and how the law protects you.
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
              2. DATA WE COLLECT
            </h2>
            <p style={{ marginBottom: '20px' }}>
              We may collect, use, store and transfer different kinds of personal data about you:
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
                Identity Data: first name, last name, username, date of birth
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Contact Data: email address, telephone numbers
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Financial Data: account details, transaction history
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Technical Data: IP address, browser type, device information
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Usage Data: how you use our platform and services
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
              3. HOW WE USE YOUR DATA
            </h2>
            <p style={{ marginBottom: '20px' }}>
              We will only use your personal data when the law allows us to. Most commonly, we will use your personal data:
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
                To provide and maintain our banking services
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                To process your transactions and manage your accounts
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                To comply with legal and regulatory obligations
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                To improve our platform and develop new features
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
              4. DATA SECURITY
            </h2>
            <p style={{ marginBottom: '20px' }}>
              We have put in place appropriate security measures to prevent your personal data from being accidentally lost,
              used or accessed in an unauthorized way, altered or disclosed. We implement industry-standard encryption,
              including WebAuthn for biometric authentication, JWT for secure token-based authentication, and WebAssembly
              for high-performance cryptography.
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
              5. YOUR LEGAL RIGHTS
            </h2>
            <p style={{ marginBottom: '20px' }}>
              Under certain circumstances, you have rights under data protection laws in relation to your personal data:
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
                Request access to your personal data
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Request correction of your personal data
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Request erasure of your personal data
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Object to processing of your personal data
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Request the transfer of your personal data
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
              6. CONTACT US
            </h2>
            <p style={{ marginBottom: '20px' }}>
              If you have any questions about this privacy policy or our privacy practices, please contact us at:
            </p>
            <div style={{
              padding: '30px',
              backgroundColor: '#0f0f0f',
              border: '2px solid #1a1a1a',
              marginTop: '20px'
            }}>
              <p style={{ margin: '10px 0', color: '#00ff88' }}>
                Email: privacy@banking-system.com
              </p>
              <p style={{ margin: '10px 0', color: '#00ff88' }}>
                Address: 123 Financial District, Banking Tower, Floor 42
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

export default PrivacyPolicy;
