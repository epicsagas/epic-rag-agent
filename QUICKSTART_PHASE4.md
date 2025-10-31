# Phase 4 Quick Start Guide

> **Get your Epic RAG system running with monitoring in 5 minutes**

---

## 🚀 Local Development (Docker Compose)

### 1. Start Everything

```bash
# Clone and navigate
cd epic-rag-agent

# Start all services (including Prometheus & Grafana)
docker-compose up -d

# Check status
docker-compose ps
```

### 2. Access Services

| Service | URL | Credentials |
|---------|-----|-------------|
| **Gateway** | http://localhost:8080 | - |
| **Processor** | http://localhost:8081 | - |
| **Agent** | http://localhost:8000 | - |
| **Prometheus** | http://localhost:9090 | - |
| **Grafana** | http://localhost:3000 | admin/admin |
| **Elasticsearch** | http://localhost:9222 | - |
| **Qdrant** | http://localhost:6333 | - |

### 3. View Metrics

```bash
# Gateway metrics
curl http://localhost:8080/metrics

# Processor metrics
curl http://localhost:8081/metrics

# Prometheus targets
open http://localhost:9090/targets

# Grafana dashboards
open http://localhost:3000
# Login: admin/admin
# Navigate to: Dashboards → Epic RAG System Overview
```

### 4. Test the System

```bash
# Health check
curl http://localhost:8080/health

# Process a document (example)
curl -X POST http://localhost:8081/ingest \
  -F "file=@document.pdf" \
  -F "chunking_strategy=semantic"

# Query the agent
curl -X POST http://localhost:8000/ask \
  -H "Content-Type: application/json" \
  -d '{"query": "What is machine learning?", "use_hybrid_search": true}'
```

---

## ☸️ Kubernetes Deployment

### Prerequisites

- Kubernetes cluster (minikube, GKE, EKS, AKS)
- kubectl configured
- Docker images built or pulled from registry

### 1. Create Secrets

```bash
# Required secrets
kubectl create secret generic epic-rag-secrets \
  --from-literal=openai-api-key="sk-proj-YOUR-KEY-HERE" \
  --from-literal=jwt-secret="$(openssl rand -hex 32)" \
  --namespace=epic-rag \
  --dry-run=client -o yaml | kubectl apply -f -
```

### 2. Deploy

```bash
# Deploy all services
cd k8s/base
kubectl apply -k .

# Watch deployment
kubectl get pods -n epic-rag -w
```

### 3. Verify

```bash
# Check pods
kubectl get pods -n epic-rag

# Check services
kubectl get services -n epic-rag

# View logs
kubectl logs -f deployment/epic-rag-gateway -n epic-rag
```

### 4. Access Services

```bash
# Port forward gateway
kubectl port-forward svc/epic-rag-gateway 8080:80 -n epic-rag

# Test
curl http://localhost:8080/health
```

---

## 🔄 CI/CD Pipeline

### Automatic Builds

Every push to `main` or `develop` triggers:
1. Run all tests (Python + Rust)
2. Build Docker images
3. Push to GitHub Container Registry
4. Run security scans

### Manual Deployment

1. Go to GitHub → Actions → "Deploy to Kubernetes"
2. Click "Run workflow"
3. Select:
   - **Environment**: staging or production
   - **Version**: branch name, tag, or SHA
4. Click "Run workflow"
5. Monitor deployment progress
6. Verify with smoke tests

---

## 📊 Monitoring

### Grafana Dashboard

1. Open http://localhost:3000 (login: admin/admin)
2. Navigate to **Dashboards**
3. Select **Epic RAG System Overview**

**Key Panels:**
- Request rate and latency
- Error rates
- Processing throughput
- Service health status
- Active jobs

### Prometheus Queries

Access http://localhost:9090 and try these queries:

```promql
# Request rate
rate(http_requests_total[5m])

# P95 latency
histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))

# Error rate
rate(http_requests_total{status=~"5.."}[5m])

# Active processing jobs
processing_jobs_active
```

### Alerts (Coming Soon)

- High error rate (> 1%)
- High latency (p95 > 1s)
- Service down
- Low disk space

---

## 🛠️ Development

### Run Tests

```bash
# Python agent
cd agent
poetry run pytest -v

# Rust gateway
cd gateway
cargo test

# Rust processor
cd processor
cargo test
```

### Build Docker Images

```bash
# Build all services
docker-compose build

# Build specific service
docker-compose build gateway
docker-compose build processor
docker-compose build agent
```

### View Logs

```bash
# All services
docker-compose logs -f

# Specific service
docker-compose logs -f gateway
docker-compose logs -f processor
docker-compose logs -f agent

# Kubernetes
kubectl logs -f deployment/epic-rag-gateway -n epic-rag
```

---

## 🐛 Troubleshooting

### Service Won't Start

```bash
# Check logs
docker-compose logs gateway
docker-compose logs processor
docker-compose logs agent

# Common issues:
# - Missing OpenAI API key in .env
# - Port already in use
# - Elasticsearch/Qdrant not ready
```

### Prometheus Not Scraping

```bash
# Check metrics endpoint
curl http://localhost:8080/metrics
curl http://localhost:8081/metrics

# Check Prometheus targets
open http://localhost:9090/targets

# If targets are down:
# 1. Verify service is running
# 2. Check docker network connectivity
# 3. Review prometheus.yml configuration
```

### K8s Pod CrashLoopBackOff

```bash
# View pod logs
kubectl logs <pod-name> -n epic-rag

# Describe pod
kubectl describe pod <pod-name> -n epic-rag

# Common causes:
# - Missing secrets
# - Image pull errors
# - Resource limits too low
# - Health check failures
```

---

## 📚 Next Steps

1. **Explore Grafana** - Customize dashboards for your needs
2. **Review Metrics** - Understand system behavior and bottlenecks
3. **Scale Services** - Adjust replica counts in K8s deployments
4. **Set Up Alerts** - Configure Prometheus Alertmanager
5. **Implement Tracing** - Add OpenTelemetry for distributed tracing

---

## 🔗 Quick Links

- **Full Documentation**: `PHASE4_IMPLEMENTATION.md`
- **Summary**: `PHASE4_SUMMARY.md`
- **Original Plan**: `PLAN.md`
- **API Reference**: `API_REFERENCE.md`

---

## 🆘 Get Help

**Issue?** Check the troubleshooting section above or:
- Review logs: `docker-compose logs -f`
- Check service health: `curl http://localhost:8080/health`
- Verify configuration: `.env` file and `docker-compose.yml`
- Consult documentation: See linked files above

---

**Happy Building! 🚀**
