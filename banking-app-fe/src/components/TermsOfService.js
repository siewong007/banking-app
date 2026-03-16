import React, { useEffect } from 'react';
import { useNavigate } from 'react-router-dom';

const TermsOfService = () => {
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
          TERMS OF SERVICE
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
              1. ACCEPTANCE OF TERMS
            </h2>
            <p style={{ marginBottom: '20px' }}>
              By accessing and using Banking-System ("the Platform"), you accept and agree to be bound by the terms
              and provision of this agreement. If you do not agree to abide by the above, please do not use this service.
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
              2. USE OF SERVICE
            </h2>
            <p style={{ marginBottom: '20px' }}>
              You agree to use the Platform only for lawful purposes and in accordance with these Terms. You agree not to:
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
                Use the Platform in any way that violates any applicable law or regulation
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Engage in any conduct that restricts or inhibits anyone's use of the Platform
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Attempt to gain unauthorized access to any portion of the Platform
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Transmit any viruses, malware, or other malicious code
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
              3. ACCOUNT RESPONSIBILITIES
            </h2>
            <p style={{ marginBottom: '20px' }}>
              When you create an account with us, you must provide accurate, complete, and current information.
              Failure to do so constitutes a breach of the Terms, which may result in immediate termination of
              your account on our Platform.
            </p>
            <p style={{ marginBottom: '20px' }}>
              You are responsible for safeguarding your account credentials and for any activities or actions
              under your account. You must notify us immediately upon becoming aware of any breach of security
              or unauthorized use of your account.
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
              4. FINANCIAL TRANSACTIONS
            </h2>
            <p style={{ marginBottom: '20px' }}>
              All financial transactions conducted through the Platform are subject to the following terms:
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
                Transactions are processed securely using industry-standard encryption
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                You are responsible for ensuring sufficient funds in your account
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Transaction fees may apply and will be disclosed before confirmation
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Disputed transactions must be reported within 30 days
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
              5. INTELLECTUAL PROPERTY
            </h2>
            <p style={{ marginBottom: '20px' }}>
              The Platform and its entire contents, features, and functionality (including but not limited to all
              information, software, text, displays, images, video, and audio, and the design, selection, and arrangement
              thereof) are owned by Banking-System, its licensors, or other providers of such material and are protected
              by copyright, trademark, patent, trade secret, and other intellectual property or proprietary rights laws.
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
              6. LIMITATION OF LIABILITY
            </h2>
            <p style={{ marginBottom: '20px' }}>
              In no event shall Banking-System, nor its directors, employees, partners, agents, suppliers, or affiliates,
              be liable for any indirect, incidental, special, consequential or punitive damages, including without
              limitation, loss of profits, data, use, goodwill, or other intangible losses, resulting from:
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
                Your access to or use of or inability to access or use the Platform
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                marginBottom: '10px',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Any conduct or content of any third party on the Platform
              </li>
              <li style={{
                padding: '12px 0 12px 30px',
                borderLeft: '2px solid #00ff88',
                position: 'relative'
              }}>
                <span style={{ color: '#00ff88', position: 'absolute', left: '10px' }}>•</span>
                Unauthorized access, use or alteration of your transmissions or content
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
              7. TERMINATION
            </h2>
            <p style={{ marginBottom: '20px' }}>
              We may terminate or suspend your account immediately, without prior notice or liability, for any reason
              whatsoever, including without limitation if you breach the Terms. Upon termination, your right to use
              the Platform will immediately cease.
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
              8. CHANGES TO TERMS
            </h2>
            <p style={{ marginBottom: '20px' }}>
              We reserve the right to modify or replace these Terms at any time. If a revision is material, we will
              try to provide at least 30 days' notice prior to any new terms taking effect. What constitutes a material
              change will be determined at our sole discretion.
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
              9. CONTACT INFORMATION
            </h2>
            <p style={{ marginBottom: '20px' }}>
              If you have any questions about these Terms, please contact us at:
            </p>
            <div style={{
              padding: '30px',
              backgroundColor: '#0f0f0f',
              border: '2px solid #1a1a1a',
              marginTop: '20px'
            }}>
              <p style={{ margin: '10px 0', color: '#00ff88' }}>
                Email: legal@banking-system.com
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

export default TermsOfService;
