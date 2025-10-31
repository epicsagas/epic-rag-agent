# Epic RAG Agent - Monitoring & Observability

**Version**: 1.0.0  
**Last Updated**: 2025-10-31  
**Status**: Production Ready ✅

---

## 📋 Overview

This directory contains the complete monitoring and observability stack for the Epic RAG Agent system, including:

- **Prometheus**: Metrics collection and alerting
- **Grafana**: Metrics visualization and dashboards
- **Alert Rules**: Production-ready alerting configuration
- **Recording Rules**: Performance-optimized pre-computed metrics

---

## 🏗️ Architecture

```
monitoring/
├── prometheus/
│   ├── prometheus.yml      # Scrape configuration
│   ├── alerts.yml          # Alerting rules (50+ alerts)
│   └── rules.yml           # Recording rules (performance)
│
└── grafana/
    ├── dashboards/
    │   ├── epic-rag-overview.json      # System overview
    │   ├── gateway-detailed.json       # Gateway metrics
    │   ├── processor-detailed.json     # Document processing
    │   └── agent-detailed.json         # RAG & vector search
    │
    └── provisioning/
        ├── datasources/
        │   └── prometheus.yml          # Prometheus datasource
        └── dashboards/
            └── dashboard.yml           # Dashboard auto-load config
```

---

## 🚀 Quick Start

### Local Development

```bash
# Start all services including monitoring
docker-compose up -d

# Access monitoring interfaces
# Prometheus: http://localhost:9090
# Grafana:    http://localhost:3000 (admin/admin)

# View metrics from services
curl http://localhost:8080/metrics  # Gateway
curl http://localhost:8081/metrics  # Processor
curl http://localhost:8000/metrics  # Agent

# Check Prometheus targets
open http://localhost:9090/targets

# View Grafana dashboards
open http://localhost:3000/dashboards
```

### Kubernetes Deployment

```bash
# Deploy Prometheus & Grafana to Kubernetes
kubectl apply -k k8s/monitoring/

# Port-forward for local access
kubectl port-forward -n monitoring svc/prometheus 9090:9090
kubectl port-forward -n monitoring svc/grafana 3000:3000
```

---

## 📊 Dashboards

### 1. Epic RAG System Overview
**File**: `grafana/dashboards/epic-rag-overview.json`

**Provides**:
- Overall system health
- Cross-service request rates
- System-wide latency percentiles
- Error rates and success rates
- Resource utilization summary

**Use Case**: High-level health monitoring and SLA compliance

---

### 2. Gateway Detailed Metrics
**File**: `grafana/dashboards/gateway-detailed.json`

**Metrics**:
- Request rate by endpoint
- Response time distribution (p50, p95, p99)
- HTTP status code breakdown
- Error rate percentage
- CPU and memory usage
- Open file descriptors
- Request duration heatmap

**Stat Panels**:
- Throughput (requests/min)
- Average response time
- Success rate percentage
- Service uptime

**Use Case**: API gateway performance analysis and debugging

---

### 3. Processor Detailed Metrics
**File**: `grafana/dashboards/processor-detailed.json`

**Metrics**:
- Document processing rate
- Processing duration percentiles
- Documents pending queue size
- Processing success/failure rates
- Chunk generation statistics
- Storage operations (Elasticsearch, Qdrant)
- Embedding generation performance
- File type distribution

**Alerts**:
- High document queue
- Processing stalls
- High failure rates

**Use Case**: Document processing pipeline monitoring

---

### 4. Agent Detailed Metrics
**File**: `grafana/dashboards/agent-detailed.json`

**Metrics**:
- Query request rate
- Query response time
- Vector search performance
- Search results quality
- RAG context statistics
- LLM API calls and errors
- LLM response time
- Cache hit rate
- Token usage (input/output)
- User satisfaction scores

**Use Case**: RAG system performance and quality monitoring

---

## 🚨 Alerting Rules

### Alert Configuration
**File**: `prometheus/alerts.yml`

**Categories** (50+ alerts):

1. **Service Availability**
   - ServiceDown
   - ServiceFlapping

2. **Performance**
   - HighRequestLatency
   - VeryHighRequestLatency
   - HighThroughput

3. **Error Rates**
   - HighErrorRate (>5%)
   - CriticalErrorRate (>10%)
   - High4xxRate (>20%)

4. **Resource Utilization**
   - HighMemoryUsage (>1.5GB)
   - CriticalMemoryUsage (>2GB)
   - HighCPUUsage (>80%)

5. **Document Processing**
   - DocumentProcessingStalled
   - HighDocumentProcessingLatency
   - HighDocumentProcessingFailureRate

6. **Storage Backends**
   - ElasticsearchDown
   - QdrantDown
   - StorageOperationSlow

7. **Vector Search**
   - VectorSearchLatencyHigh
   - VectorSearchFailureRate

8. **SLA Violations**
   - SLAViolation_Availability (<99.5%)
   - SLAViolation_ResponseTime (>3s)

### Alert Severity Levels

| Severity | Description | Response Time |
|----------|-------------|---------------|
| **critical** | Service down, data loss risk | Immediate (< 5 min) |
| **warning** | Degraded performance | Within 30 min |
| **info** | Informational, no action | Review daily |

### Testing Alerts

```bash
# Trigger a test alert (simulate high latency)
ab -n 10000 -c 100 http://localhost:8080/slow-endpoint

# Check firing alerts
curl http://localhost:9090/api/v1/alerts | jq '.data.alerts[] | select(.state=="firing")'

# Validate alert rules
docker exec epic-rag-prometheus promtool check rules /etc/prometheus/alerts.yml
```

---

## 📈 Recording Rules

### Performance Optimization
**File**: `prometheus/rules.yml`

Recording rules pre-compute frequently used queries to improve dashboard performance.

**Rule Groups**:

1. **HTTP Request Metrics**
   - `job:http_requests:rate5m`
   - `job:http_requests_success_rate:percent`
   - `job:http_requests_error_rate:percent`

2. **Latency Metrics**
   - `job:http_request_duration_seconds:p50`
   - `job:http_request_duration_seconds:p95`
   - `job:http_request_duration_seconds:p99`

3. **Document Processing**
   - `processor:documents_processed:rate5m`
   - `processor:documents_success_rate:percent`
   - `processor:document_processing_duration:p95`

4. **Vector Search**
   - `agent:vector_search_requests:rate5m`
   - `agent:vector_search_success_rate:percent`
   - `agent:vector_search_duration:p95`

5. **System Aggregates**
   - `epic_rag:total_requests:rate5m`
   - `epic_rag:overall_success_rate:percent`
   - `epic_rag:total_memory_gb:current`

### Benefits

- **Faster Dashboard Load**: Pre-computed metrics load instantly
- **Reduced Prometheus Load**: Complex queries computed once
- **Historical Data**: Recording rules create new time series

---

## 🔍 Prometheus Configuration

### Scrape Targets
**File**: `prometheus/prometheus.yml`

| Job Name | Target | Scrape Interval | Metrics Path |
|----------|--------|-----------------|--------------|
| `epic-rag-gateway` | gateway:8080 | 10s | /metrics |
| `epic-rag-processor` | processor:8081 | 10s | /metrics |
| `epic-rag-agent` | agent:8000 | 10s | /metrics |
| `elasticsearch` | elasticsearch:9200 | 30s | /_prometheus/metrics |
| `qdrant` | qdrant:6333 | 30s | /metrics |
| `prometheus` | localhost:9090 | 15s | /metrics |

### Global Configuration

```yaml
global:
  scrape_interval: 15s
  evaluation_interval: 15s
  external_labels:
    cluster: 'epic-rag-cluster'
    environment: 'development'
```

### Reloading Configuration

```bash
# Reload Prometheus without restart
curl -X POST http://localhost:9090/-/reload

# Or send SIGHUP signal
docker exec epic-rag-prometheus killall -HUP prometheus
```

---

## 📚 Key Metrics Reference

### Gateway Metrics

| Metric Name | Type | Description |
|-------------|------|-------------|
| `http_requests_total` | Counter | Total HTTP requests |
| `http_request_duration_seconds` | Histogram | Request latency distribution |
| `http_requests_in_flight` | Gauge | Concurrent requests |
| `process_resident_memory_bytes` | Gauge | Memory usage |
| `process_cpu_seconds_total` | Counter | CPU time |

### Processor Metrics

| Metric Name | Type | Description |
|-------------|------|-------------|
| `documents_processed_total` | Counter | Successfully processed documents |
| `documents_failed_total` | Counter | Failed document processing |
| `documents_pending` | Gauge | Documents in queue |
| `document_processing_duration_seconds` | Histogram | Processing time |
| `chunks_generated_total` | Counter | Text chunks created |
| `embeddings_generated_total` | Counter | Embeddings created |
| `storage_operations_total` | Counter | Storage backend operations |

### Agent Metrics

| Metric Name | Type | Description |
|-------------|------|-------------|
| `query_requests_total` | Counter | Total queries |
| `vector_search_requests_total` | Counter | Vector searches performed |
| `vector_search_failures_total` | Counter | Failed searches |
| `vector_search_duration_seconds` | Histogram | Search latency |
| `llm_api_calls_total` | Counter | LLM API calls |
| `llm_tokens_input_total` | Counter | Input tokens used |
| `llm_tokens_output_total` | Counter | Output tokens generated |
| `cache_hits_total` | Counter | Cache hits |
| `cache_misses_total` | Counter | Cache misses |

---

## 🛠️ Troubleshooting

### Prometheus Not Scraping Targets

```bash
# Check Prometheus targets status
curl http://localhost:9090/api/v1/targets | jq '.data.activeTargets[] | {job: .labels.job, health: .health}'

# Check service metrics endpoint
curl http://localhost:8080/metrics

# Verify network connectivity
docker exec epic-rag-prometheus ping gateway
```

### Grafana Dashboard Not Loading

```bash
# Check Grafana logs
docker logs epic-rag-grafana

# Verify dashboard provisioning
docker exec epic-rag-grafana ls -la /etc/grafana/provisioning/dashboards/

# Restart Grafana
docker restart epic-rag-grafana
```

### Missing Metrics

```bash
# Query Prometheus for available metrics
curl http://localhost:9090/api/v1/label/__name__/values | jq '.data[]' | grep epic_rag

# Check if metric exists
curl -G http://localhost:9090/api/v1/query \
  --data-urlencode 'query=up{job="epic-rag-gateway"}'
```

### Alert Not Firing

```bash
# Check alert rules syntax
docker exec epic-rag-prometheus promtool check rules /etc/prometheus/alerts.yml

# View pending/firing alerts
open http://localhost:9090/alerts

# Test alert expression
curl -G http://localhost:9090/api/v1/query \
  --data-urlencode 'query=up{job=~"epic-rag-.*"} == 0'
```

---

## 📖 Best Practices

### 1. Dashboard Organization

- **System Overview**: Start here for health checks
- **Service Detailed**: Deep dive into specific service issues
- **Use Variables**: Filter by environment, instance, etc.
- **Annotations**: Mark deployments and incidents

### 2. Alert Tuning

- **Start Conservative**: Avoid alert fatigue
- **Tune Thresholds**: Adjust based on baseline metrics
- **Use `for` Clause**: Prevent flapping alerts
- **Group Related Alerts**: Bundle related conditions

### 3. Query Optimization

- **Use Recording Rules**: For frequently queried metrics
- **Limit Time Range**: Shorter ranges = faster queries
- **Aggregate When Possible**: `sum by (job)` vs `sum`
- **Use `rate()` for Counters**: Not raw counter values

### 4. Data Retention

```yaml
# Prometheus retention (in prometheus.yml)
--storage.tsdb.retention.time=15d
--storage.tsdb.retention.size=50GB
```

### 5. Security

```bash
# Enable Grafana authentication
# Change default admin password
# Use TLS for Prometheus scraping
# Restrict network access to metrics endpoints
```

---

## 🚀 Production Checklist

- [ ] All services expose `/metrics` endpoint
- [ ] Prometheus scraping all targets successfully
- [ ] Grafana dashboards loaded and displaying data
- [ ] Alert rules validated with `promtool`
- [ ] Critical alerts tested and verified
- [ ] Alert notifications configured (email, Slack, PagerDuty)
- [ ] Data retention policy configured
- [ ] Backup strategy for Prometheus data
- [ ] Access control and authentication enabled
- [ ] TLS certificates configured (if production)
- [ ] Monitoring system itself monitored (meta-monitoring)

---

## 📞 Support & Resources

### Internal Resources

- **Runbooks**: `/docs/runbooks/`
- **Architecture**: `PHASE4_IMPLEMENTATION.md`
- **Setup Guide**: `QUICKSTART_PHASE4.md`

### External Resources

- [Prometheus Documentation](https://prometheus.io/docs/)
- [Grafana Documentation](https://grafana.com/docs/)
- [PromQL Cheat Sheet](https://promlabs.com/promql-cheat-sheet/)
- [Awesome Prometheus Alerts](https://awesome-prometheus-alerts.grep.to/)

### Community

- **Issues**: [GitHub Issues](https://github.com/your-org/epic-rag-agent/issues)
- **Discussions**: [GitHub Discussions](https://github.com/your-org/epic-rag-agent/discussions)

---

## 🔄 Maintenance

### Regular Tasks

**Daily**:
- Review firing alerts
- Check system overview dashboard
- Verify all targets are up

**Weekly**:
- Review alert trends
- Tune alert thresholds if needed
- Check Prometheus disk usage

**Monthly**:
- Review and update dashboards
- Validate recording rules performance
- Update alert runbooks

### Version Updates

```bash
# Update Prometheus
docker pull prom/prometheus:latest
docker-compose up -d prometheus

# Update Grafana
docker pull grafana/grafana:latest
docker-compose up -d grafana

# Validate configuration after updates
docker exec epic-rag-prometheus promtool check config /etc/prometheus/prometheus.yml
```

---

## 📄 License

This monitoring configuration is part of the Epic RAG Agent project.

**Generated**: 2025-10-31  
**Maintainer**: AI Development Team  
**Status**: Production Ready ✅

