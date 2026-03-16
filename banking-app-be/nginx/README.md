# Nginx Configuration for Production

This directory contains nginx configuration for production deployment.

## SSL Certificates

Before running the production docker-compose, you need to generate SSL certificates:

### Option 1: Self-Signed Certificates (Development/Testing)

```bash
# Generate self-signed certificate
openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
  -keyout nginx/ssl/key.pem \
  -out nginx/ssl/cert.pem \
  -subj "/C=US/ST=State/L=City/O=Organization/CN=localhost"
```

### Option 2: Let's Encrypt (Production)

For production, use Let's Encrypt with certbot:

```bash
# Install certbot
brew install certbot

# Generate certificates (requires domain and port 80/443 accessible)
sudo certbot certonly --standalone -d yourdomain.com

# Copy certificates
cp /etc/letsencrypt/live/yourdomain.com/fullchain.pem nginx/ssl/cert.pem
cp /etc/letsencrypt/live/yourdomain.com/privkey.pem nginx/ssl/key.pem
```

### Option 3: Use Existing Certificates

Copy your existing certificates to:
- `nginx/ssl/cert.pem` - Certificate file
- `nginx/ssl/key.pem` - Private key file

## Configuration

The `nginx.conf` file includes:
- HTTP to HTTPS redirect
- Rate limiting for API endpoints
- Security headers
- SSL/TLS configuration
- WebSocket support
- Proxy settings for backend

## Running Production

```bash
# Generate SSL certificates first (see above)
# Then start with docker-compose
docker-compose -f docker-compose.prod.yml up -d
```

## Security Notes

1. Always use proper SSL certificates in production
2. Update the `server_name` in nginx.conf with your actual domain
3. Review and adjust rate limiting based on your needs
4. Keep nginx and SSL certificates up to date
5. Monitor nginx logs in `/var/log/nginx/`
