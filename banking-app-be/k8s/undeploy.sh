#!/bin/bash

# Kubernetes Undeployment Script for Banking System
# This script removes the entire banking system from Kubernetes

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

NAMESPACE="banking-system"

echo -e "${YELLOW}========================================${NC}"
echo -e "${YELLOW}Banking System Kubernetes Undeployment${NC}"
echo -e "${YELLOW}========================================${NC}"
echo ""

read -p "Are you sure you want to undeploy the banking system? (yes/no): " CONFIRM

if [ "$CONFIRM" != "yes" ]; then
    echo -e "${GREEN}Undeployment cancelled.${NC}"
    exit 0
fi

echo -e "${YELLOW}Removing Ingress...${NC}"
kubectl delete -f base/ingress.yaml --ignore-not-found=true

echo -e "${YELLOW}Removing Frontend...${NC}"
kubectl delete -f base/frontend-deployment.yaml --ignore-not-found=true

echo -e "${YELLOW}Removing Backend...${NC}"
kubectl delete -f base/backend-deployment.yaml --ignore-not-found=true

echo -e "${YELLOW}Removing Redis...${NC}"
kubectl delete -f base/redis-deployment.yaml --ignore-not-found=true

echo -e "${YELLOW}Removing PostgreSQL...${NC}"
kubectl delete -f base/postgres-statefulset.yaml --ignore-not-found=true

echo -e "${YELLOW}Removing Secrets...${NC}"
kubectl delete -f base/secrets.yaml --ignore-not-found=true

echo -e "${YELLOW}Removing ConfigMaps...${NC}"
kubectl delete -f base/configmap.yaml --ignore-not-found=true

read -p "Do you want to delete the namespace (this will remove all PVCs and data)? (yes/no): " DELETE_NAMESPACE

if [ "$DELETE_NAMESPACE" == "yes" ]; then
    echo -e "${RED}Deleting namespace and all data...${NC}"
    kubectl delete namespace ${NAMESPACE} --ignore-not-found=true
    echo -e "${GREEN}Namespace deleted.${NC}"
else
    echo -e "${YELLOW}Namespace retained. PVCs and data are preserved.${NC}"
fi

echo ""
echo -e "${GREEN}========================================${NC}"
echo -e "${GREEN}Undeployment Complete!${NC}"
echo -e "${GREEN}========================================${NC}"
