#!/bin/bash
################################################################################
# Banking System - Docker Deployment Manager
# Simple Docker-based deployment without Kubernetes complexity
################################################################################
set -e
trap 'echo -e "\n${RED}Error occurred at line $LINENO. Exiting...${NC}" >&2' ERR

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
MAGENTA='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m'

# Config
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FRONTEND_DIR="${SCRIPT_DIR}/../banking-system-fe"
NETWORK_NAME="banking-network"
POSTGRES_CONTAINER="banking-postgres"
REDIS_CONTAINER="banking-redis"
BACKEND_CONTAINER="banking-backend"
FRONTEND_CONTAINER="banking-frontend"

# Database config
DB_NAME="banking_db"
DB_USER="banking_user"
DB_PASSWORD="banking_password"
DB_PORT="5432"
REDIS_PORT="6379"
BACKEND_PORT="8080"
FRONTEND_PORT="3000"

# ────────────────────────────── Helper Functions ──────────────────────────────
print_header() {
    echo -e "${CYAN}"
    echo "╔════════════════════════════════════════════════════════════╗"
    echo "║       Banking System - Docker Deployment Manager          ║"
    echo "╚════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
}

print_step() { echo -e "${BLUE}==>${NC} ${MAGENTA}$1${NC}"; }
print_success() { echo -e "${GREEN}✓ $1${NC}"; }
print_error() { echo -e "${RED}✗ Error: $1${NC}"; }
print_warning() { echo -e "${YELLOW}⚠ Warning: $1${NC}"; }
print_info() { echo -e "${CYAN}ℹ Info: $1${NC}"; }

show_help() {
    cat << EOF
${CYAN}Banking System Docker Deployment Manager${NC}

${YELLOW}USAGE:${NC}
  $0 <command> [options]

${YELLOW}COMMANDS:${NC}
  ${GREEN}init${NC}              Complete initial deployment (network + database + services)
  ${GREEN}start${NC}             Start all containers
  ${GREEN}stop${NC}              Stop all containers
  ${GREEN}restart${NC}           Restart all containers
  ${GREEN}redeploy-fe${NC}       Redeploy frontend only (pull latest image)
  ${GREEN}redeploy-be${NC}       Redeploy backend only (pull latest image)
  ${GREEN}refresh-data${NC}      Refresh database with sample data
  ${GREEN}migrate${NC}           Run database migrations
  ${GREEN}logs-fe${NC}           Show frontend logs
  ${GREEN}logs-be${NC}           Show backend logs
  ${GREEN}logs-db${NC}           Show database logs
  ${GREEN}status${NC}            Show containers status
  ${GREEN}destroy${NC}           Stop and remove all containers

${YELLOW}OPTIONS:${NC}
  --follow, -f          Follow logs (for logs-* commands)
  --tail N              Show last N lines of logs (default: 100)

${YELLOW}EXAMPLES:${NC}
  $0 init               # Full initial deployment
  $0 start              # Start all containers
  $0 redeploy-fe        # Redeploy frontend with latest image
  $0 redeploy-be        # Redeploy backend with latest image
  $0 refresh-data       # Reset database with sample data
  $0 logs-be -f         # Follow backend logs
  $0 status             # Check container status

${YELLOW}COMMON WORKFLOWS:${NC}
  ${CYAN}First time setup:${NC}
    $0 init

  ${CYAN}After pushing new frontend image:${NC}
    $0 redeploy-fe

  ${CYAN}After pushing new backend image:${NC}
    $0 redeploy-be

  ${CYAN}Reset test data:${NC}
    $0 refresh-data

  ${CYAN}View logs:${NC}
    $0 logs-be -f

EOF
    exit 0
}

# ────────────────────────────── Docker Functions ──────────────────────────────
check_docker() {
    print_step "Checking Docker..."
    if ! docker ps &> /dev/null; then
        print_error "Docker is not running"
        echo ""
        echo "Please start Docker Desktop:"
        echo "  open -a Docker"
        exit 1
    fi
    print_success "Docker is running"
}

create_network() {
    print_step "Creating Docker network..."
    if docker network inspect $NETWORK_NAME &> /dev/null; then
        print_info "Network already exists"
    else
        docker network create $NETWORK_NAME
        print_success "Network created"
    fi
}

# ────────────────────────────── Database Functions ──────────────────────────────
start_postgres() {
    print_step "Starting PostgreSQL..."

    if docker ps -a --format '{{.Names}}' | grep -q "^${POSTGRES_CONTAINER}$"; then
        if docker ps --format '{{.Names}}' | grep -q "^${POSTGRES_CONTAINER}$"; then
            print_info "PostgreSQL already running"
            return
        else
            print_info "Starting existing PostgreSQL container"
            docker start $POSTGRES_CONTAINER
            sleep 3
            print_success "PostgreSQL started"
            return
        fi
    fi

    docker run -d \
        --name $POSTGRES_CONTAINER \
        --network $NETWORK_NAME \
        -e POSTGRES_DB=$DB_NAME \
        -e POSTGRES_USER=$DB_USER \
        -e POSTGRES_PASSWORD=$DB_PASSWORD \
        -p $DB_PORT:5432 \
        -v banking-postgres-data:/var/lib/postgresql/data \
        postgres:14-alpine

    print_info "Waiting for PostgreSQL to be ready..."
    sleep 5

    # Wait for postgres to be ready
    local retries=30
    while [ $retries -gt 0 ]; do
        if docker exec $POSTGRES_CONTAINER pg_isready -U $DB_USER &> /dev/null; then
            print_success "PostgreSQL is ready"
            return
        fi
        retries=$((retries - 1))
        sleep 1
    done

    print_error "PostgreSQL failed to start"
    exit 1
}

start_redis() {
    print_step "Starting Redis..."

    if docker ps -a --format '{{.Names}}' | grep -q "^${REDIS_CONTAINER}$"; then
        if docker ps --format '{{.Names}}' | grep -q "^${REDIS_CONTAINER}$"; then
            print_info "Redis already running"
            return
        else
            print_info "Starting existing Redis container"
            docker start $REDIS_CONTAINER
            sleep 2
            print_success "Redis started"
            return
        fi
    fi

    docker run -d \
        --name $REDIS_CONTAINER \
        --network $NETWORK_NAME \
        -p $REDIS_PORT:6379 \
        -v banking-redis-data:/data \
        redis:7-alpine

    sleep 2
    print_success "Redis started"
}

run_migrations() {
    print_step "Running database migrations..."

    # Copy migrations to container
    docker cp "$SCRIPT_DIR/migrations" $POSTGRES_CONTAINER:/tmp/migrations

    # Run migrations
    docker exec $POSTGRES_CONTAINER bash -c "
        cd /tmp/migrations &&
        for f in \$(ls *.sql | sort); do
            echo \"Running \$f...\";
            psql -U $DB_USER -d $DB_NAME -f \"\$f\" 2>&1 | grep -v 'NOTICE' || true
        done
    "

    print_success "Migrations complete"
}

inject_sample_data() {
    print_step "Injecting sample data..."

    # Truncate existing data
    docker exec $POSTGRES_CONTAINER psql -U $DB_USER -d $DB_NAME -c "
        TRUNCATE users, accounts, transactions, audit_logs, passkeys, refresh_tokens, webauthn_challenges CASCADE;
    " > /dev/null 2>&1

    # Insert sample users
    docker exec $POSTGRES_CONTAINER psql -U $DB_USER -d $DB_NAME -c "
        INSERT INTO users (email, password_hash, first_name, last_name, phone, is_active, is_verified, role, created_at, updated_at)
        VALUES
            ('admin@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Admin', 'User', '+1234567890', true, true, 'admin', NOW(), NOW()),
            ('john.doe@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'John', 'Doe', '+1234567891', true, true, 'user', NOW(), NOW()),
            ('jane.smith@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Jane', 'Smith', '+1234567892', true, true, 'user', NOW(), NOW()),
            ('bob.wilson@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Bob', 'Wilson', '+1234567893', true, true, 'user', NOW(), NOW()),
            ('alice.brown@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Alice', 'Brown', '+1234567894', true, true, 'user', NOW(), NOW()),
            ('superuser@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Super', 'Admin', '+1234567899', true, true, 'superuser', NOW(), NOW()),
            ('manager@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'Manager', 'User', '+1234567898', true, true, 'manager', NOW(), NOW()),
            ('viewer@banking.test', '\$2y\$12\$o17iZA0b3C9FUtjYF8bDSO8e3zKzKBG51LXjadNtv3CRpHaI2l7aa', 'View', 'Only', '+1234567897', true, true, 'viewer', NOW(), NOW());
    " > /dev/null 2>&1

    # Assign roles
    docker exec $POSTGRES_CONTAINER psql -U $DB_USER -d $DB_NAME -c "
        INSERT INTO user_roles (user_id, role_id)
        SELECT u.id, r.id FROM users u JOIN roles r ON r.name = u.role
        WHERE u.email IN ('admin@banking.test','john.doe@banking.test','jane.smith@banking.test','bob.wilson@banking.test','alice.brown@banking.test','superuser@banking.test','manager@banking.test','viewer@banking.test')
        ON CONFLICT DO NOTHING;
    " > /dev/null 2>&1

    # Insert sample accounts
    docker exec $POSTGRES_CONTAINER psql -U $DB_USER -d $DB_NAME -c "
        INSERT INTO accounts (user_id, account_number, account_type, currency, balance, is_active, created_at, updated_at)
        VALUES
            (1, 'ACC0000001', 'checking', 'USD', 10000.00, true, NOW(), NOW()),
            (2, 'ACC0010001', 'checking', 'USD', 5000.00, true, NOW(), NOW()),
            (2, 'ACC0010002', 'savings', 'USD', 15000.00, true, NOW(), NOW()),
            (3, 'ACC0020001', 'checking', 'USD', 3200.50, true, NOW(), NOW()),
            (3, 'ACC0020002', 'savings', 'USD', 8750.25, true, NOW(), NOW()),
            (4, 'ACC0030001', 'checking', 'EUR', 2500.00, true, NOW(), NOW()),
            (5, 'ACC0040001', 'checking', 'GBP', 1800.75, true, NOW(), NOW()),
            (5, 'ACC0040002', 'savings', 'GBP', 5200.00, true, NOW(), NOW()),
            (6, 'ACC0100001', 'checking', 'USD', 100000.00, true, NOW(), NOW()),
            (7, 'ACC0110001', 'checking', 'USD', 50000.00, true, NOW(), NOW()),
            (8, 'ACC0120001', 'checking', 'USD', 1000.00, true, NOW(), NOW());
    " > /dev/null 2>&1

    # Insert sample transactions
    docker exec $POSTGRES_CONTAINER psql -U $DB_USER -d $DB_NAME -c "
        INSERT INTO transactions (from_account_id, to_account_id, amount, currency, transaction_type, description, status, reference_number, created_at, updated_at)
        VALUES
            (2, 4, 500.00, 'USD', 'transfer', 'Transfer to Jane', 'completed', 'TXN001', NOW(), NOW()),
            (NULL, 2, 1000.00, 'USD', 'deposit', 'Initial deposit', 'completed', 'TXN002', NOW() - INTERVAL '30 days', NOW() - INTERVAL '30 days'),
            (4, 2, 200.00, 'USD', 'transfer', 'Payment for services', 'completed', 'TXN003', NOW() - INTERVAL '15 days', NOW() - INTERVAL '15 days');
    " > /dev/null 2>&1

    print_success "Sample data injected"

    echo ""
    print_info "Test Users Created (password: password123):"
    echo "  • superuser@banking.test - Full system access"
    echo "  • admin@banking.test - Administrative access"
    echo "  • manager@banking.test - Limited admin access"
    echo "  • john.doe@banking.test - Regular user"
    echo "  • jane.smith@banking.test - Regular user"
    echo "  • bob.wilson@banking.test - Regular user"
    echo "  • alice.brown@banking.test - Regular user"
    echo "  • viewer@banking.test - Read-only access"
    echo ""
}

# ────────────────────────────── Application Functions ──────────────────────────────
start_backend() {
    print_step "Starting backend..."

    # Check if image exists locally
    if ! docker images | grep -q "banking-backend"; then
        print_error "Backend image not found. Please run './build.sh backend' first"
        exit 1
    fi

    if docker ps -a --format '{{.Names}}' | grep -q "^${BACKEND_CONTAINER}$"; then
        if docker ps --format '{{.Names}}' | grep -q "^${BACKEND_CONTAINER}$"; then
            print_info "Backend already running"
            return
        else
            print_info "Starting existing backend container"
            docker start $BACKEND_CONTAINER
            sleep 3
            print_success "Backend started"
            return
        fi
    fi

    docker run -d \
        --name $BACKEND_CONTAINER \
        --network $NETWORK_NAME \
        -e DATABASE_URL="postgres://${DB_USER}:${DB_PASSWORD}@${POSTGRES_CONTAINER}:5432/${DB_NAME}" \
        -e REDIS_URL="redis://${REDIS_CONTAINER}:6379" \
        -e JWT_SECRET="dev-jwt-secret-key-for-development-only" \
        -e BANKING_JWT__SECRET="dev-jwt-secret-key-for-development-only" \
        -e BANKING_WEBAUTHN__RP_ID="localhost" \
        -e BANKING_WEBAUTHN__RP_ORIGIN="http://localhost:3000" \
        -e RUN_MODE="development" \
        -e RUST_LOG="info" \
        -p $BACKEND_PORT:8080 \
        banking-backend:latest

    sleep 3
    print_success "Backend started"
}

start_frontend() {
    print_step "Starting frontend..."

    # Check if image exists locally
    if ! docker images | grep -q "banking-frontend"; then
        print_error "Frontend image not found. Please run './build.sh frontend' first"
        exit 1
    fi

    if docker ps -a --format '{{.Names}}' | grep -q "^${FRONTEND_CONTAINER}$"; then
        if docker ps --format '{{.Names}}' | grep -q "^${FRONTEND_CONTAINER}$"; then
            print_info "Frontend already running"
            return
        else
            print_info "Starting existing frontend container"
            docker start $FRONTEND_CONTAINER
            sleep 2
            print_success "Frontend started"
            return
        fi
    fi

    docker run -d \
        --name $FRONTEND_CONTAINER \
        --network $NETWORK_NAME \
        -p $FRONTEND_PORT:80 \
        banking-frontend:latest

    sleep 2
    print_success "Frontend started"
}

# ────────────────────────────── Status Functions ──────────────────────────────
show_status() {
    print_header

    print_step "Docker Containers Status:"
    echo ""

    # Check each container
    local containers=("$POSTGRES_CONTAINER" "$REDIS_CONTAINER" "$BACKEND_CONTAINER" "$FRONTEND_CONTAINER")
    local labels=("PostgreSQL" "Redis" "Backend" "Frontend")

    for i in "${!containers[@]}"; do
        local container="${containers[$i]}"
        local label="${labels[$i]}"

        if docker ps --format '{{.Names}}' | grep -q "^${container}$"; then
            echo -e "  ${GREEN}✓${NC} ${label}: ${GREEN}Running${NC}"
        elif docker ps -a --format '{{.Names}}' | grep -q "^${container}$"; then
            echo -e "  ${RED}✗${NC} ${label}: ${RED}Stopped${NC}"
        else
            echo -e "  ${YELLOW}○${NC} ${label}: ${YELLOW}Not created${NC}"
        fi
    done

    echo ""
    print_step "Access URLs:"
    if docker ps --format '{{.Names}}' | grep -q "^${FRONTEND_CONTAINER}$"; then
        echo "  Frontend: ${CYAN}http://localhost:${FRONTEND_PORT}${NC}"
    fi
    if docker ps --format '{{.Names}}' | grep -q "^${BACKEND_CONTAINER}$"; then
        echo "  Backend:  ${CYAN}http://localhost:${BACKEND_PORT}${NC}"
        echo "  Health:   ${CYAN}http://localhost:${BACKEND_PORT}/api/v1/health${NC}"
    fi
    echo ""
}

# ────────────────────────────── Main Commands ──────────────────────────────
cmd_init() {
    print_header
    print_step "Starting complete deployment..."

    check_docker
    create_network
    start_postgres
    start_redis
    run_migrations
    inject_sample_data
    start_backend
    start_frontend

    echo ""
    print_success "Deployment complete!"
    echo ""
    show_status
}

cmd_start() {
    print_header
    print_step "Starting all containers..."

    check_docker
    create_network
    start_postgres
    start_redis
    start_backend
    start_frontend

    echo ""
    print_success "All containers started!"
    show_status
}

cmd_stop() {
    print_header
    print_step "Stopping all containers..."

    for container in $FRONTEND_CONTAINER $BACKEND_CONTAINER $REDIS_CONTAINER $POSTGRES_CONTAINER; do
        if docker ps --format '{{.Names}}' | grep -q "^${container}$"; then
            docker stop $container
            print_info "Stopped $container"
        fi
    done

    print_success "All containers stopped!"
}

cmd_restart() {
    print_header
    print_step "Restarting all containers..."

    cmd_stop
    echo ""
    cmd_start
}

cmd_redeploy_fe() {
    print_header
    print_step "Redeploying frontend..."

    # Stop and remove old container
    if docker ps -a --format '{{.Names}}' | grep -q "^${FRONTEND_CONTAINER}$"; then
        docker stop $FRONTEND_CONTAINER 2>/dev/null || true
        docker rm $FRONTEND_CONTAINER 2>/dev/null || true
        print_info "Removed old frontend container"
    fi

    # Start new container
    start_frontend

    print_success "Frontend redeployed!"
}

cmd_redeploy_be() {
    print_header
    print_step "Redeploying backend..."

    # Stop and remove old container
    if docker ps -a --format '{{.Names}}' | grep -q "^${BACKEND_CONTAINER}$"; then
        docker stop $BACKEND_CONTAINER 2>/dev/null || true
        docker rm $BACKEND_CONTAINER 2>/dev/null || true
        print_info "Removed old backend container"
    fi

    # Start new container
    start_backend

    print_success "Backend redeployed!"
}

cmd_refresh_data() {
    print_header

    if ! docker ps --format '{{.Names}}' | grep -q "^${POSTGRES_CONTAINER}$"; then
        print_error "PostgreSQL is not running. Start it with: $0 start"
        exit 1
    fi

    inject_sample_data
}

cmd_migrate() {
    print_header

    if ! docker ps --format '{{.Names}}' | grep -q "^${POSTGRES_CONTAINER}$"; then
        print_error "PostgreSQL is not running. Start it with: $0 start"
        exit 1
    fi

    run_migrations
}

cmd_logs_fe() {
    if ! docker ps --format '{{.Names}}' | grep -q "^${FRONTEND_CONTAINER}$"; then
        print_error "Frontend container is not running"
        exit 1
    fi
    docker logs "$@" $FRONTEND_CONTAINER
}

cmd_logs_be() {
    if ! docker ps --format '{{.Names}}' | grep -q "^${BACKEND_CONTAINER}$"; then
        print_error "Backend container is not running"
        exit 1
    fi
    docker logs "$@" $BACKEND_CONTAINER
}

cmd_logs_db() {
    if ! docker ps --format '{{.Names}}' | grep -q "^${POSTGRES_CONTAINER}$"; then
        print_error "PostgreSQL container is not running"
        exit 1
    fi
    docker logs "$@" $POSTGRES_CONTAINER
}

cmd_destroy() {
    print_header
    print_warning "This will stop and remove all containers (data volumes will be preserved)"
    read -p "Are you sure? (yes/no): " -r

    if [[ ! $REPLY =~ ^[Yy][Ee][Ss]$ ]]; then
        print_info "Cancelled"
        exit 0
    fi

    print_step "Destroying deployment..."

    for container in $FRONTEND_CONTAINER $BACKEND_CONTAINER $REDIS_CONTAINER $POSTGRES_CONTAINER; do
        if docker ps -a --format '{{.Names}}' | grep -q "^${container}$"; then
            docker stop $container 2>/dev/null || true
            docker rm $container 2>/dev/null || true
            print_info "Removed $container"
        fi
    done

    print_success "Deployment destroyed!"
    print_info "To remove data volumes as well, run: docker volume prune"
}

# ────────────────────────────── Main ──────────────────────────────
COMMAND="${1:-}"
shift || true

case "$COMMAND" in
    init)
        cmd_init
        ;;
    start)
        cmd_start
        ;;
    stop)
        cmd_stop
        ;;
    restart)
        cmd_restart
        ;;
    redeploy-fe)
        cmd_redeploy_fe
        ;;
    redeploy-be)
        cmd_redeploy_be
        ;;
    refresh-data)
        cmd_refresh_data
        ;;
    migrate)
        cmd_migrate
        ;;
    logs-fe)
        cmd_logs_fe "$@"
        ;;
    logs-be)
        cmd_logs_be "$@"
        ;;
    logs-db)
        cmd_logs_db "$@"
        ;;
    status)
        show_status
        ;;
    destroy)
        cmd_destroy
        ;;
    help|--help|-h|"")
        show_help
        ;;
    *)
        print_error "Unknown command: $COMMAND"
        echo ""
        show_help
        ;;
esac
