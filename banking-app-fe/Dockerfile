# Multi-stage build for React frontend with WASM support
FROM node:24-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install all dependencies (including dev dependencies for build)
RUN npm install

# Copy Vite entrypoint, config, and source code
COPY index.html ./
COPY vite.config.js ./
COPY public ./public
COPY src ./src

# Copy WASM crypto module (built by deploy script)
COPY wasm-crypto ./wasm-crypto

# Build the application with WASM
ENV NODE_OPTIONS="--max-old-space-size=4096"
RUN npm run build

# Production stage with latest stable Nginx
FROM nginx:1.30-alpine

# Copy built files from builder (Vite outputs to dist/)
COPY --from=builder /app/dist /usr/share/nginx/html

# Copy custom Nginx configuration
COPY nginx.conf /etc/nginx/conf.d/default.conf

# Create nginx cache and run directories and set permissions
RUN mkdir -p /var/cache/nginx/client_temp /var/cache/nginx/proxy_temp /var/cache/nginx/fastcgi_temp /var/cache/nginx/uwsgi_temp /var/cache/nginx/scgi_temp && \
    chown -R nginx:nginx /var/cache/nginx && \
    mkdir -p /run/nginx && \
    chown -R nginx:nginx /run/nginx

# Add healthcheck
RUN apk add --no-cache curl

HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost/ || exit 1

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
