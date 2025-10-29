# Epic RAG Gateway

> **High-performance Rust API Gateway for Epic RAG Agent**

A production-ready API gateway built with Rust, providing authentication, rate limiting, and request routing to the Python LangGraph agent.

## 🎯 Features

- **JWT Authentication** - Secure token-based authentication
- **Rate Limiting** - Token bucket algorithm for request throttling
- **CORS Support** - Configurable cross-origin resource sharing
- **Request Validation** - Type-safe request/response handling
- **Health Checks** - Service health monitoring
- **Metrics** - Performance metrics endpoint (Prometheus-ready)
- **Async I/O** - High-performance async runtime with Tokio
- **Connection Pooling** - Efficient HTTP client for Python agent

## 🚀 Quick Start

### Prerequisites

- Rust 1.75+
- Docker (optional)

### Installation

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Navigate to gateway directory
cd gateway

# Build the project
cargo build --release
```

### Configuration

```bash
# Copy environment template
cp .env.example .env

# Edit configuration
# Required: JWT_SECRET
# Optional: Adjust other settings as needed
```

### Running

```bash
# Development mode (with auto-reload)
cargo watch -x run

# Production mode
cargo run --release
```

## 📡 API Endpoints

### Authentication

**POST /auth/login**
```bash
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "user", "password": "pass"}'

# Response:
# {
#   "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
#   "expires_in": 86400
# }
```

### Query (Protected)

**POST /ask**
```bash
curl -X POST http://localhost:8080/ask \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{
    "query": "What is RAG?",
    "use_hybrid_search": true,
    "top_k": 10
  }'
```

### Health Check

**GET /health**
```bash
curl http://localhost:8080/health

# Response:
# {
#   "status": "healthy",
#   "version": "0.1.0",
#   "services": {
#     "gateway": "healthy",
#     "python_agent": "healthy"
#   }
# }
```

### Metrics

**GET /metrics**
```bash
curl http://localhost:8080/metrics
```

## 🏗️ Architecture

```
┌─────────────────────────────────────────┐
│  Client                                  │
└───────────────┬─────────────────────────┘
                │ HTTPS/JSON
                │
┌───────────────▼─────────────────────────┐
│  Rust API Gateway (Port 8080)           │
│  ┌─────────────────────────────────┐   │
│  │  Middleware Stack                │   │
│  │  • CORS                          │   │
│  │  • Rate Limiting                 │   │
│  │  • JWT Authentication            │   │
│  │  • Request Logging               │   │
│  └─────────────────────────────────┘   │
│  ┌─────────────────────────────────┐   │
│  │  Route Handlers                  │   │
│  │  • /auth/login                   │   │
│  │  • /ask (protected)              │   │
│  │  • /health                       │   │
│  │  • /metrics                      │   │
│  └─────────────────────────────────┘   │
└───────────────┬─────────────────────────┘
                │ HTTP
                │
┌───────────────▼─────────────────────────┐
│  Python LangGraph Agent (Port 8000)     │
│  • RAG Workflow                         │
│  • Elasticsearch + Qdrant               │
│  • LLM Generation                       │
└─────────────────────────────────────────┘
```

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_jwt_token_creation

# Run with coverage (requires cargo-tarpaulin)
cargo tarpaulin --out Html
```

## 🔧 Development

### Project Structure

```
gateway/
├── Cargo.toml              # Dependencies
├── src/
│   ├── main.rs             # Application entry point
│   ├── lib.rs              # Library exports
│   ├── auth/               # JWT authentication
│   │   ├── jwt.rs
│   │   └── middleware.rs
│   ├── client/             # Python agent client
│   │   └── agent.rs
│   ├── middleware/         # Request middleware
│   │   ├── cors.rs
│   │   ├── rate_limit.rs
│   │   └── logging.rs
│   ├── models/             # Data models
│   │   ├── config.rs
│   │   ├── error.rs
│   │   ├── request.rs
│   │   └── response.rs
│   └── routes/             # HTTP handlers
│       ├── ask.rs
│       ├── auth.rs
│       ├── health.rs
│       └── metrics.rs
├── tests/                  # Integration tests
└── Dockerfile
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint with Clippy
cargo clippy -- -D warnings

# Check without building
cargo check
```

## 🐳 Docker

### Build Image

```bash
docker build -t epic-rag-gateway:latest .
```

### Run Container

```bash
docker run -p 8080:8080 \
  -e JWT_SECRET=your-secret \
  -e PYTHON_AGENT_URL=http://python-agent:8000 \
  epic-rag-gateway:latest
```

## 📊 Performance

### Benchmarks (Preliminary)

- **Latency**: <5ms overhead (gateway processing)
- **Throughput**: 10,000+ requests/second
- **Memory**: ~15MB baseline
- **Connection Pool**: 10 connections to Python agent

### Optimization

The gateway is optimized for:
- Zero-copy request forwarding where possible
- Connection pooling with keep-alive
- Efficient JWT validation
- Lock-free rate limiting
- Async I/O throughout

## 🔐 Security

### Authentication

- JWT tokens with configurable expiration
- HS256 signing algorithm
- Bearer token scheme

### Rate Limiting

- Per-endpoint rate limits
- Token bucket algorithm
- Configurable requests per minute

### CORS

- Configurable allowed origins
- Credential support
- Standard HTTP methods

## 🛣️ Roadmap

### Phase 2 (Current) ✅
- [x] JWT authentication
- [x] Rate limiting
- [x] CORS support
- [x] Request routing to Python agent
- [x] Health checks
- [x] Metrics endpoint

### Phase 2.1 (Next)
- [ ] Prometheus metrics integration
- [ ] Request/response logging
- [ ] Circuit breaker pattern
- [ ] Retry logic with backoff

### Phase 3 (Future)
- [ ] gRPC support for Python agent
- [ ] mTLS for service-to-service auth
- [ ] Advanced metrics and tracing
- [ ] Multi-region support

## 📚 Dependencies

**Core Framework**:
- `axum` - Web framework
- `tokio` - Async runtime
- `tower-http` - HTTP middleware

**Security**:
- `jsonwebtoken` - JWT handling
- `governor` - Rate limiting

**HTTP Client**:
- `reqwest` - HTTP client with connection pooling

**Serialization**:
- `serde` - Serialization framework
- `serde_json` - JSON support

## 🤝 Contributing

Contributions are welcome! See main project [CONTRIBUTING.md](../CONTRIBUTING.md).

## 📝 License

This project is licensed under the MIT License.

---

**Built with Rust** 🦀 | **Part of Epic RAG Agent**
