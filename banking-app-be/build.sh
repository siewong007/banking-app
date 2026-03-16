#!/bin/bash
################################################################################
# Banking System - Build & Push Script
# Build Docker images and optionally push to registry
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
REGISTRY="${DOCKER_REGISTRY:-localhost:5005}"
IMAGE_TAG="${IMAGE_TAG:-latest}"

# Flags
SKIP_WASM=false
PUSH=false

# ────────────────────────────── Helper Functions ──────────────────────────────
print_header() {
    echo -e "${CYAN}"
    echo "╔════════════════════════════════════════════════════════════╗"
    echo "║       Banking System - Build & Push Script                ║"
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
${CYAN}Banking System Build & Push Script${NC}

${YELLOW}USAGE:${NC}
  $0 <target> [options]

${YELLOW}TARGETS:${NC}
  ${GREEN}all${NC}               Build both frontend and backend
  ${GREEN}frontend${NC}          Build frontend image only
  ${GREEN}backend${NC}           Build backend image only
  ${GREEN}wasm${NC}              Build WASM module only

${YELLOW}OPTIONS:${NC}
  --push              Push images to registry after building
  --skip-wasm         Skip WASM build (backend/frontend only)
  --registry URL      Docker registry URL (default: localhost:5005)
  --tag TAG           Image tag (default: latest)

${YELLOW}EXAMPLES:${NC}
  ${CYAN}Build everything:${NC}
    $0 all

  ${CYAN}Build and push both images:${NC}
    $0 all --push

  ${CYAN}Build only frontend:${NC}
    $0 frontend

  ${CYAN}Build only backend:${NC}
    $0 backend

  ${CYAN}Build with custom registry:${NC}
    $0 all --registry myregistry.com --tag v1.0.0 --push

  ${CYAN}Quick rebuild without WASM:${NC}
    $0 all --skip-wasm

${YELLOW}WORKFLOW:${NC}
  ${CYAN}Development (local Docker):${NC}
    1. $0 all                    # Build images
    2. ./deploy.sh redeploy-fe   # Deploy frontend
    3. ./deploy.sh redeploy-be   # Deploy backend

  ${CYAN}Production (with registry):${NC}
    1. $0 all --push --registry registry.example.com --tag v1.0.0
    2. Deploy using pushed images

EOF
    exit 0
}

# ────────────────────────────── Build Functions ──────────────────────────────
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

build_wasm() {
    if [ "$SKIP_WASM" = true ]; then
        print_warning "Skipping WASM build"
        return
    fi

    print_step "Building WASM crypto module..."

    if [ ! -d "$SCRIPT_DIR/wasm-crypto" ]; then
        print_error "wasm-crypto directory not found at $SCRIPT_DIR/wasm-crypto"
        exit 1
    fi

    cd "$SCRIPT_DIR/wasm-crypto"

    # Check if wasm-pack is installed
    if ! command -v wasm-pack &> /dev/null; then
        print_info "Installing wasm-pack..."
        cargo install wasm-pack
    fi

    print_info "Compiling WASM (optimized for size and performance)..."
    wasm-pack build --target bundler --release

    # Copy to frontend if it exists
    if [ -d "$FRONTEND_DIR" ]; then
        print_info "Copying WASM package to frontend..."
        rm -rf "$FRONTEND_DIR/wasm-crypto"
        cp -r "$SCRIPT_DIR/wasm-crypto/pkg" "$FRONTEND_DIR/wasm-crypto"
    else
        print_warning "Frontend directory not found at $FRONTEND_DIR"
    fi

    cd "$SCRIPT_DIR"
    print_success "WASM build complete"
}

build_backend() {
    print_step "Building backend Docker image..."

    if [ ! -f "$SCRIPT_DIR/Dockerfile" ]; then
        print_error "Backend Dockerfile not found at $SCRIPT_DIR/Dockerfile"
        exit 1
    fi

    local image_name="banking-backend"
    local full_image="$image_name:$IMAGE_TAG"

    print_info "Building $full_image..."
    docker build \
        -t $full_image \
        -t "$image_name:latest" \
        "$SCRIPT_DIR"

    # Also tag with registry if specified
    if [ "$REGISTRY" != "localhost:5005" ] || [ "$PUSH" = true ]; then
        docker tag $full_image "$REGISTRY/$full_image"
        docker tag "$image_name:latest" "$REGISTRY/$image_name:latest"
        print_info "Tagged as $REGISTRY/$full_image"
    fi

    print_success "Backend image built: $full_image"
}

build_frontend() {
    print_step "Building frontend Docker image..."

    if [ ! -d "$FRONTEND_DIR" ]; then
        print_error "Frontend directory not found at $FRONTEND_DIR"
        exit 1
    fi

    if [ ! -f "$FRONTEND_DIR/Dockerfile" ]; then
        print_error "Frontend Dockerfile not found at $FRONTEND_DIR/Dockerfile"
        exit 1
    fi

    local image_name="banking-frontend"
    local full_image="$image_name:$IMAGE_TAG"

    print_info "Building $full_image..."
    docker build \
        -t $full_image \
        -t "$image_name:latest" \
        -f "$FRONTEND_DIR/Dockerfile" \
        "$FRONTEND_DIR"

    # Also tag with registry if specified
    if [ "$REGISTRY" != "localhost:5005" ] || [ "$PUSH" = true ]; then
        docker tag $full_image "$REGISTRY/$full_image"
        docker tag "$image_name:latest" "$REGISTRY/$image_name:latest"
        print_info "Tagged as $REGISTRY/$full_image"
    fi

    print_success "Frontend image built: $full_image"
}

push_images() {
    if [ "$PUSH" != true ]; then
        return
    fi

    print_step "Pushing images to registry: $REGISTRY"

    # Push backend
    if docker images --format "{{.Repository}}:{{.Tag}}" | grep -q "^banking-backend:$IMAGE_TAG$"; then
        print_info "Pushing backend..."
        docker push "$REGISTRY/banking-backend:$IMAGE_TAG"
        docker push "$REGISTRY/banking-backend:latest"
        print_success "Backend pushed"
    fi

    # Push frontend
    if docker images --format "{{.Repository}}:{{.Tag}}" | grep -q "^banking-frontend:$IMAGE_TAG$"; then
        print_info "Pushing frontend..."
        docker push "$REGISTRY/banking-frontend:$IMAGE_TAG"
        docker push "$REGISTRY/banking-frontend:latest"
        print_success "Frontend pushed"
    fi

    print_success "All images pushed to $REGISTRY"
}

show_summary() {
    echo ""
    print_step "Build Summary:"
    echo ""

    # Check what was built
    if docker images --format "{{.Repository}}:{{.Tag}}" | grep -q "^banking-backend:$IMAGE_TAG$"; then
        echo -e "  ${GREEN}✓${NC} Backend:  banking-backend:$IMAGE_TAG"
    fi

    if docker images --format "{{.Repository}}:{{.Tag}}" | grep -q "^banking-frontend:$IMAGE_TAG$"; then
        echo -e "  ${GREEN}✓${NC} Frontend: banking-frontend:$IMAGE_TAG"
    fi

    if [ "$PUSH" = true ]; then
        echo ""
        print_info "Images pushed to: $REGISTRY"
    fi

    echo ""
    print_step "Next Steps:"
    if [ "$PUSH" = true ]; then
        echo "  Deploy the pushed images to your environment"
    else
        echo "  Run: ./deploy.sh redeploy-fe    # Redeploy frontend"
        echo "  Run: ./deploy.sh redeploy-be    # Redeploy backend"
        echo "  Run: ./deploy.sh init           # Full deployment"
    fi
    echo ""
}

# ────────────────────────────── Main Commands ──────────────────────────────
cmd_all() {
    print_header
    check_docker
    build_wasm
    build_backend
    build_frontend
    push_images
    show_summary
}

cmd_frontend() {
    print_header
    check_docker
    build_wasm
    build_frontend
    push_images
    show_summary
}

cmd_backend() {
    print_header
    check_docker
    build_backend
    push_images
    show_summary
}

cmd_wasm() {
    print_header
    build_wasm
    print_success "WASM build complete!"
}

# ────────────────────────────── Main ──────────────────────────────
TARGET="${1:-}"
shift || true

# Parse options
while [[ $# -gt 0 ]]; do
    case $1 in
        --push)
            PUSH=true
            ;;
        --skip-wasm)
            SKIP_WASM=true
            ;;
        --registry)
            REGISTRY="$2"
            shift
            ;;
        --tag)
            IMAGE_TAG="$2"
            shift
            ;;
        --help|-h)
            show_help
            ;;
        *)
            print_error "Unknown option: $1"
            show_help
            ;;
    esac
    shift
done

case "$TARGET" in
    all)
        cmd_all
        ;;
    frontend|fe)
        cmd_frontend
        ;;
    backend|be)
        cmd_backend
        ;;
    wasm)
        cmd_wasm
        ;;
    help|--help|-h|"")
        show_help
        ;;
    *)
        print_error "Unknown target: $TARGET"
        echo ""
        show_help
        ;;
esac
