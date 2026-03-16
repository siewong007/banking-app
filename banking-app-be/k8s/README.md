# Kubernetes Deployment for Banking System

This directory contains Kubernetes manifests and deployment scripts for the banking system.

## Architecture

The deployment consists of:
- **PostgreSQL StatefulSet**: Database with persistent storage
- **Redis Deployment**: Caching and session storage
- **Backend Deployment**: Rust API server (3 replicas)
- **Frontend Deployment**: React app with Nginx (3 replicas)
- **Ingress**: Routes traffic to frontend and backend

## Prerequisites

1. **Kubernetes Cluster**:
   - Local: Minikube, Kind, or Docker Desktop
   - Cloud: GKE, EKS, AKS, or DigitalOcean Kubernetes

2. **kubectl**: Kubernetes CLI tool
   ```bash
   # Install kubectl
   curl -LO "https://dl.k8s.io/release/$(curl -L -s https://dl.k8s.io/release/stable.txt)/bin/linux/amd64/kubectl"
   chmod +x kubectl
   sudo mv kubectl /usr/local/bin/
   ```

3. **Docker Registry**: For storing images
   - Local: `docker run -d -p 5000:5000 --name registry registry:2`
   - Cloud: Docker Hub, GCR, ECR, or ACR

4. **Ingress Controller**:
   ```bash
   # For Nginx Ingress Controller
   kubectl apply -f https://raw.githubusercontent.com/kubernetes/ingress-nginx/controller-v1.8.1/deploy/static/provider/cloud/deploy.yaml
   ```

5. **Cert-Manager** (for SSL/TLS):
   ```bash
   kubectl apply -f https://github.com/cert-manager/cert-manager/releases/download/v1.13.0/cert-manager.yaml
   ```

## Quick Start

### 1. Configure Secrets

Before deploying, update the secrets in `base/secrets.yaml` with actual values:

```bash
# Generate base64 encoded secrets
echo -n 'your-strong-password' | base64
echo -n 'your-jwt-secret' | base64

# Or use kubectl to create secrets
kubectl create secret generic banking-secrets \
  --from-literal=postgres-password=YOUR_PASSWORD \
  --from-literal=jwt-secret=YOUR_JWT_SECRET \
  --from-literal=smtp-username=YOUR_SMTP_USER \
  --from-literal=smtp-password=YOUR_SMTP_PASS \
  -n banking-system --dry-run=client -o yaml > base/secrets-prod.yaml
```

### 2. Update Ingress Domain

Edit `base/ingress.yaml` and replace `yourdomain.com` with your actual domain.

### 3. Deploy

```bash
# Deploy everything
./deploy.sh

# Or manually apply each manifest
kubectl apply -f base/namespace.yaml
kubectl apply -f base/configmap.yaml
kubectl apply -f base/secrets.yaml
kubectl apply -f base/postgres-statefulset.yaml
kubectl apply -f base/redis-deployment.yaml
kubectl apply -f base/backend-deployment.yaml
kubectl apply -f base/frontend-deployment.yaml
kubectl apply -f base/ingress.yaml
```

### 4. Verify Deployment

```bash
# Check all pods
kubectl get pods -n banking-system

# Check services
kubectl get svc -n banking-system

# Check ingress
kubectl get ingress -n banking-system

# View logs
kubectl logs -f -l app=banking-backend -n banking-system
kubectl logs -f -l app=banking-frontend -n banking-system
```

## Configuration

### ConfigMaps

ConfigMaps store non-sensitive configuration:
- Database connection settings
- Application settings
- PostgreSQL tuning parameters

Edit `base/configmap.yaml` to modify settings.

### Secrets

Secrets store sensitive data:
- Database passwords
- JWT secrets
- SMTP credentials
- WebAuthn configuration

**IMPORTANT**: Never commit actual secrets to version control!

### Resource Limits

Current resource allocation:
- **PostgreSQL**: 512Mi-2Gi RAM, 250m-1 CPU
- **Redis**: 128Mi-512Mi RAM, 100m-500m CPU
- **Backend**: 256Mi-1Gi RAM, 250m-1 CPU (3 replicas)
- **Frontend**: 128Mi-512Mi RAM, 100m-500m CPU (3 replicas)

Adjust in deployment manifests based on your cluster capacity.

## Scaling

### Manual Scaling

```bash
# Scale backend
kubectl scale deployment banking-backend --replicas=5 -n banking-system

# Scale frontend
kubectl scale deployment banking-frontend --replicas=5 -n banking-system
```

### Horizontal Pod Autoscaler (HPA)

```bash
# Create HPA for backend
kubectl autoscale deployment banking-backend \
  --cpu-percent=70 \
  --min=3 \
  --max=10 \
  -n banking-system

# Create HPA for frontend
kubectl autoscale deployment banking-frontend \
  --cpu-percent=70 \
  --min=3 \
  --max=10 \
  -n banking-system
```

## Monitoring

### Logs

```bash
# Stream backend logs
kubectl logs -f -l app=banking-backend -n banking-system

# Stream frontend logs
kubectl logs -f -l app=banking-frontend -n banking-system

# Stream all logs
kubectl logs -f --all-containers=true -n banking-system
```

### Health Checks

```bash
# Check backend health
kubectl exec -it deployment/banking-backend -n banking-system -- wget -O- http://localhost:8080/api/v1/health

# Port forward to access locally
kubectl port-forward svc/backend-service 8080:8080 -n banking-system
```

### Events

```bash
# View events
kubectl get events -n banking-system --sort-by='.lastTimestamp'
```

## Troubleshooting

### Pods Not Starting

```bash
# Describe pod to see events
kubectl describe pod <pod-name> -n banking-system

# Check logs
kubectl logs <pod-name> -n banking-system

# Check if images are pulling
kubectl get pods -n banking-system -o wide
```

### Database Connection Issues

```bash
# Check PostgreSQL logs
kubectl logs -l app=postgres -n banking-system

# Test connection from backend
kubectl exec -it deployment/banking-backend -n banking-system -- sh
# Inside pod:
# wget -O- postgres-service:5432
```

### Ingress Not Working

```bash
# Check ingress controller
kubectl get pods -n ingress-nginx

# Check ingress configuration
kubectl describe ingress banking-ingress -n banking-system

# Check service endpoints
kubectl get endpoints -n banking-system
```

## Backup and Restore

### Backup PostgreSQL

```bash
# Backup database
kubectl exec -it postgres-0 -n banking-system -- pg_dump -U banking_user banking_db > backup.sql

# Or use persistent volume snapshots (cloud-specific)
```

### Restore PostgreSQL

```bash
# Restore database
kubectl exec -i postgres-0 -n banking-system -- psql -U banking_user banking_db < backup.sql
```

## Cleanup

```bash
# Remove all resources but keep data
./undeploy.sh

# Remove everything including namespace and data
kubectl delete namespace banking-system
```

## Production Considerations

1. **Secrets Management**: Use external secret managers (Vault, AWS Secrets Manager, etc.)
2. **SSL/TLS**: Configure cert-manager with Let's Encrypt for automatic certificate management
3. **Monitoring**: Deploy Prometheus and Grafana for metrics
4. **Logging**: Use EFK/ELK stack for centralized logging
5. **Backups**: Implement automated database backups using Velero or cloud-native solutions
6. **Network Policies**: Implement network policies to restrict pod-to-pod communication
7. **Pod Security**: Enable Pod Security Admission and security contexts
8. **Resource Quotas**: Set namespace resource quotas to prevent resource exhaustion
9. **High Availability**: Use multiple replicas and pod anti-affinity rules
10. **Disaster Recovery**: Plan for multi-region deployments and failover strategies

## Directory Structure

```
k8s/
├── base/                           # Base manifests
│   ├── namespace.yaml             # Namespace definition
│   ├── configmap.yaml             # Application configuration
│   ├── secrets.yaml               # Sensitive data (template)
│   ├── postgres-statefulset.yaml # PostgreSQL database
│   ├── redis-deployment.yaml     # Redis cache
│   ├── backend-deployment.yaml   # Backend API
│   ├── frontend-deployment.yaml  # Frontend app
│   └── ingress.yaml              # Ingress routing
├── overlays/                      # Kustomize overlays
│   ├── dev/                      # Development environment
│   └── prod/                     # Production environment
├── deploy.sh                     # Deployment script
├── undeploy.sh                   # Cleanup script
└── README.md                     # This file
```

## Support

For issues or questions, please refer to the main project documentation.
