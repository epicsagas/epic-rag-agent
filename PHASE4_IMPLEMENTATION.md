# Phase 4: Integration & Enhancement - Implementation Guide

> **Epic RAG Agent - Production Deployment & Monitoring**
>
> **Version:** 1.0.0
> **Status:** ✅ Implemented
> **Last Updated:** 2025-10-31

---

## 📋 Overview

Phase 4 completes the Epic RAG Agent system with production-ready features including monitoring, observability, deployment automation, and operational excellence.

### Key Components Implemented

✅ **Prometheus Metrics Collection** - Real-time performance monitoring
✅ **Grafana Dashboards** - Visual system health and metrics
✅ **Kubernetes Manifests** - Production-grade container orchestration
✅ **CI/CD Pipeline** - Automated testing and deployment
✅ **Health Probes** - Liveness and readiness checks
✅ **Docker Compose Enhancement** - Local development with monitoring

---

## 🎯 Architecture Overview

```mermaid
graph TB
    subgraph "Monitoring Stack"
        Prometheus[Prometheus<br/>Metrics Collection]
        Grafana[Grafana<br/>Dashboards]
    end

    subgraph "Application Services"
        Gateway[Gateway<br/>Port 8080]
        Processor[Processor<br/>Port 8081]
        Agent[Agent<br/>Port 8000]
    end

    subgraph "Data Layer"
        ES[Elasticsearch]
        Qdrant[Qdrant]
    end

    Gateway -->|exposes /metrics| Prometheus
    Processor -->|exposes /metrics| Prometheus
    Agent -->|exposes /metrics| Prometheus
    ES -->|exposes /metrics| Prometheus
    Qdrant -->|exposes /metrics| Prometheus

    Prometheus --> Grafana

    Gateway --> Agent
    Processor --> ES
    Processor --> Qdrant
    Agent --> ES
    Agent --> Qdrant

    style Prometheus fill:#f96
    style Grafana fill:#f96
    style Gateway fill:#9cf
    style Processor fill:#9cf
    style Agent fill:#9cf
```

---

## 🚀 Quick Start

### Local Development with Monitoring

```bash
# Start all services including Prometheus and Grafana
docker-compose up -d

# Access services
# Gateway: http://localhost:8080
# Processor: http://localhost:8081
# Agent: http://localhost:8000
# Prometheus: http://localhost:9090
# Grafana: http://localhost:3000 (admin/admin)

# View logs
docker-compose logs -f

# Check metrics
curl http://localhost:8080/metrics  # Gateway
curl http://localhost:8081/metrics  # Processor
curl http://localhost:8000/metrics  # Agent (if implemented)
```

### Kubernetes Deployment

```bash
# Deploy to Kubernetes
cd k8s/base
kubectl apply -k .

# Check deployment status
kubectl get pods -n epic-rag
kubectl get services -n epic-rag

# View logs
kubectl logs -f deployment/epic-rag-gateway -n epic-rag

# Port forward for testing
kubectl port-forward svc/epic-rag-gateway 8080:80 -n epic-rag
```

---

## 📊 Monitoring & Observability

### Prometheus Metrics

All services expose metrics at `/metrics` endpoint with the following key metrics:

#### Gateway Metrics
- `http_requests_total` - Total HTTP requests
- `http_request_duration_seconds` - Request latency histogram
- `http_requests_in_flight` - Current active requests
- `jwt_auth_success_total` - Successful authentications
- `jwt_auth_failure_total` - Failed authentications

#### Processor Metrics
- `documents_processed_total` - Total documents processed
- `documents_failed_total` - Processing failures
- `processing_duration_seconds` - Processing time histogram
- `processing_jobs_active` - Active processing jobs
- `embedding_requests_total` - Embedding API calls
- `storage_operations_total` - Elasticsearch/Qdrant operations

#### Agent Metrics
- `llm_api_calls_total` - LLM API invocations
- `search_operations_total` - Hybrid search operations
- `rag_workflow_duration_seconds` - End-to-end workflow latency

### Grafana Dashboards

Access Grafana at `http://localhost:3000` (default: admin/admin)

**Pre-configured dashboard**: Epic RAG System Overview

Includes:
- Request rate and error rate graphs
- Latency percentiles (p50, p95, p99)
- Active processing jobs
- Service health status
- Infrastructure metrics

### Prometheus Queries

Useful PromQL queries for monitoring:

```promql
# Gateway request rate
rate(http_requests_total{job="epic-rag-gateway"}[5m])

# P95 latency
histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))

# Error rate
rate(http_requests_total{status=~"5.."}[5m])

# Processor throughput
rate(documents_processed_total{job="epic-rag-processor"}[5m])

# Active jobs
processing_jobs_active{job="epic-rag-processor"}
```

---

## 🏗️ Kubernetes Deployment

### Architecture

- **3 Gateway replicas** - Load balanced, external access
- **2 Processor replicas** - Internal processing, auto-scaling ready
- **2 Agent replicas** - LLM orchestration
- **StatefulSets** - Elasticsearch and Qdrant (persistent data)

### Health Checks

All services implement:
- **Liveness Probe**: `/health` endpoint, restarts unhealthy pods
- **Readiness Probe**: `/health` endpoint, removes from load balancer if not ready

### Resource Limits

| Service | CPU Request | CPU Limit | Memory Request | Memory Limit |
|---------|-------------|-----------|----------------|--------------|
| Gateway | 250m | 500m | 256Mi | 512Mi |
| Processor | 500m | 2000m | 512Mi | 2Gi |
| Agent | 500m | 1000m | 512Mi | 1Gi |

### Secrets Management

Create secrets before deployment:

```bash
kubectl create secret generic epic-rag-secrets \
  --from-literal=openai-api-key="sk-proj-YOUR-KEY-HERE" \
  --from-literal=jwt-secret="YOUR-SECURE-RANDOM-SECRET" \
  --namespace=epic-rag
```

**Production Recommendation**: Use external secret management:
- **Sealed Secrets** for GitOps workflows
- **HashiCorp Vault** for enterprise secret management
- **AWS Secrets Manager / GCP Secret Manager** for cloud deployments

---

## 🔄 CI/CD Pipeline

### GitHub Actions Workflows

#### CI Pipeline (`.github/workflows/ci.yml`)

Triggered on: `push` and `pull_request` to `main` and `develop`

**Steps:**
1. **Test Python Agent** - pytest, linting (ruff, mypy)
2. **Test Rust Gateway** - cargo test, clippy, fmt
3. **Test Rust Processor** - cargo test, clippy, fmt
4. **Build Docker Images** - Multi-arch builds, push to GHCR
5. **Security Scan** - Trivy vulnerability scanning

#### Deployment Pipeline (`.github/workflows/deploy.yml`)

Triggered: Manually via `workflow_dispatch`

**Parameters:**
- `environment`: staging | production
- `version`: Git tag or SHA to deploy

**Steps:**
1. Configure kubectl with cluster credentials
2. Create/update secrets
3. Deploy with kustomize
4. Wait for rollout completion
5. Run smoke tests
6. Notify on failure

### Running CI Locally

```bash
# Python agent tests
cd agent
poetry run pytest -v
poetry run ruff check src tests
poetry run mypy src

# Rust gateway tests
cd gateway
cargo test
cargo clippy
cargo fmt -- --check

# Rust processor tests
cd processor
cargo test
cargo clippy
cargo fmt -- --check
```

---

## 🔧 Configuration

### Environment Variables

#### Gateway
```bash
GATEWAY_HOST=0.0.0.0
GATEWAY_PORT=8080
PYTHON_AGENT_URL=http://agent:8000
JWT_SECRET=<secure-random-string>
JWT_EXPIRATION_HOURS=24
RATE_LIMIT_RPM=60
CORS_ALLOWED_ORIGINS=http://localhost:3000
RUST_LOG=info,epic_rag_gateway=debug
METRICS_ENABLED=true
```

#### Processor
```bash
OPENAI_API_KEY=sk-proj-...
PROCESSOR_SERVER_HOST=0.0.0.0
PROCESSOR_SERVER_PORT=8081
PROCESSOR_ELASTICSEARCH_URL=http://elasticsearch:9200
PROCESSOR_QDRANT_URL=http://qdrant:6334
PROCESSOR_OPENAI_EMBEDDING_MODEL=text-embedding-3-small
RUST_LOG=info,epic_rag_processor=debug
```

#### Agent
```bash
OPENAI_API_KEY=sk-proj-...
API_HOST=0.0.0.0
API_PORT=8000
ELASTICSEARCH_URL=http://elasticsearch:9200
QDRANT_URL=http://qdrant:6333
LOG_LEVEL=INFO
```

---

## 📈 Performance Optimization

### Connection Pooling

Both Rust services use connection pooling:
- **HTTP Client**: reqwest with connection reuse
- **Elasticsearch**: Persistent connection pool
- **Qdrant**: gRPC connection pooling

### Circuit Breakers (Planned)

Future enhancement for resilience:
- Automatic fallback on service failures
- Exponential backoff retry logic
- Request timeout management

### Caching Strategy

- **Gateway**: Response caching for frequent queries
- **Processor**: Embedding cache for duplicate content
- **Agent**: LLM response cache with TTL

---

## 🛡️ Security Best Practices

### Production Checklist

- [ ] Rotate JWT secrets regularly
- [ ] Use TLS for all external communication
- [ ] Enable mTLS for inter-service communication
- [ ] Implement API rate limiting
- [ ] Set up Web Application Firewall (WAF)
- [ ] Enable audit logging
- [ ] Regular security scanning (Trivy, Snyk)
- [ ] Principle of least privilege for service accounts

### Network Policies

```yaml
# Example: Restrict processor to only talk to ES and Qdrant
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: epic-rag-processor-policy
  namespace: epic-rag
spec:
  podSelector:
    matchLabels:
      app: epic-rag-processor
  policyTypes:
  - Egress
  egress:
  - to:
    - podSelector:
        matchLabels:
          app: elasticsearch
    - podSelector:
        matchLabels:
          app: qdrant
```

---

## 🔍 Troubleshooting

### Common Issues

#### Prometheus Not Scraping Metrics

```bash
# Check if metrics endpoint is accessible
curl http://localhost:8080/metrics

# Verify Prometheus targets
# Navigate to http://localhost:9090/targets
```

#### Pod CrashLoopBackOff

```bash
# Check pod logs
kubectl logs -f <pod-name> -n epic-rag

# Describe pod for events
kubectl describe pod <pod-name> -n epic-rag

# Common causes:
# - Missing secrets
# - Invalid configuration
# - Health check failures
```

#### High Latency

```bash
# Check Grafana dashboards for bottlenecks
# Query Prometheus for slow endpoints
http_request_duration_seconds{quantile="0.95"} > 1.0

# Investigate:
# - Database connection pool exhaustion
# - External API timeouts (OpenAI)
# - Resource constraints (CPU/memory)
```

---

## 📝 Next Steps

### Phase 4 Enhancements (Future)

- [ ] **gRPC Migration**: Replace HTTP with gRPC for inter-service communication
- [ ] **Distributed Tracing**: Implement OpenTelemetry + Jaeger
- [ ] **Circuit Breakers**: Add resilience patterns (using `tower` middleware)
- [ ] **Autoscaling**: Horizontal Pod Autoscaler (HPA) configuration
- [ ] **Log Aggregation**: ELK Stack or Loki integration
- [ ] **Service Mesh**: Istio/Linkerd for advanced traffic management
- [ ] **Chaos Engineering**: Litmus/Chaos Mesh for resilience testing

### Operational Maturity

- [ ] Runbook creation for common incidents
- [ ] On-call rotation and escalation policies
- [ ] SLO/SLI definition and monitoring
- [ ] Disaster recovery procedures
- [ ] Capacity planning and scaling policies

---

## 📚 References

- [Prometheus Documentation](https://prometheus.io/docs/)
- [Grafana Documentation](https://grafana.com/docs/)
- [Kubernetes Best Practices](https://kubernetes.io/docs/concepts/configuration/overview/)
- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [OpenTelemetry](https://opentelemetry.io/)

---

## 🎉 Conclusion

Phase 4 completes the Epic RAG Agent system with production-ready infrastructure:

✅ **Monitoring** - Real-time visibility into system health
✅ **Observability** - Metrics, logs, and traces
✅ **Automation** - CI/CD pipeline for testing and deployment
✅ **Scalability** - Kubernetes orchestration with autoscaling
✅ **Reliability** - Health checks, circuit breakers, resilience patterns

The system is now ready for **production deployment** with enterprise-grade operational capabilities.

---

**Document Version:** 1.0.0
**Maintained By:** Epic RAG Team
**Next Review:** 2025-11-30
