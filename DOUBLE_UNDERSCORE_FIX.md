# Double Underscore Configuration Fix

## Problem
After fixing the environment variable names, the processor still failed with:
```
Error: ConfigError("missing field `api_key`")
```

Even though `docker-compose config` showed the environment variable was correctly set:
```yaml
PROCESSOR_OPENAI__API_KEY: sk-proj-...
```

## Root Cause
The Rust `config` crate's `Environment::with_prefix().separator()` method treats the separator as a **nested level delimiter**.

### Original Configuration (WRONG)
```rust
.add_source(Environment::with_prefix("PROCESSOR").separator("_"))
```

This caused:
- `PROCESSOR_OPENAI_API_KEY` → Remove prefix → `OPENAI_API_KEY`
- Split on `_` → `["OPENAI", "API", "KEY"]`
- Join with `.` → `openai.api.key` ❌

But the struct expected:
```rust
pub struct OpenAIConfig {
    pub api_key: String,  // This is "api_key", not nested "api.key"
}
```

## Solution
Use **double underscore** (`__`) as the separator:

```rust
.add_source(Environment::with_prefix("PROCESSOR").separator("__"))
```

Now:
- `PROCESSOR_OPENAI__API_KEY` → Remove prefix → `OPENAI__API_KEY`
- Split on `__` → `["OPENAI", "API_KEY"]`
- Join with `.` → `openai.api_key` ✅

## Files Changed

### 1. processor/src/config/settings.rs
```rust
// Before
.add_source(Environment::with_prefix("PROCESSOR").separator("_"))

// After
.add_source(Environment::with_prefix("PROCESSOR").separator("__"))
```

### 2. docker-compose.yml
Changed ALL environment variables to use `__`:
```yaml
- PROCESSOR_SERVER__HOST=0.0.0.0
- PROCESSOR_SERVER__PORT=8081
- PROCESSOR_OPENAI__API_KEY=${OPENAI_API_KEY}
- PROCESSOR_OPENAI__EMBEDDING_MODEL=text-embedding-3-small
- PROCESSOR_OPENAI__MAX_BATCH_SIZE=100
- PROCESSOR_OPENAI__TIMEOUT_SECONDS=30
- PROCESSOR_ELASTICSEARCH__URL=http://elasticsearch:9200
- PROCESSOR_ELASTICSEARCH__INDEX=epic_rag_chunks
- PROCESSOR_ELASTICSEARCH__BULK_SIZE=100
- PROCESSOR_QDRANT__URL=http://qdrant:6333
- PROCESSOR_QDRANT__COLLECTION=epic_rag_vectors
- PROCESSOR_QDRANT__VECTOR_SIZE=1536
- PROCESSOR_CHUNKING__DEFAULT_STRATEGY=semantic
- PROCESSOR_CHUNKING__DEFAULT_MAX_TOKENS=512
- PROCESSOR_CHUNKING__DEFAULT_OVERLAP=50
- PROCESSOR_CHUNKING__PRESERVE_SENTENCES=true
- PROCESSOR_PROCESSING__MAX_CONCURRENT_JOBS=10
- PROCESSOR_PROCESSING__JOB_TIMEOUT_SECONDS=300
- PROCESSOR_PROCESSING__TEMP_UPLOAD_DIR=/tmp/processor_uploads
```

### 3. processor/.env.example
Updated all variables to use `__`:
```bash
PROCESSOR_SERVER__HOST=0.0.0.0
PROCESSOR_OPENAI__API_KEY=your-key-here
PROCESSOR_ELASTICSEARCH__URL=http://localhost:9200
# ... etc
```

Added comment explaining the convention:
```bash
# Note: Use double underscores (__) to separate nested config levels
# Example: PROCESSOR_OPENAI__API_KEY maps to openai.api_key in config
```

### 4. .env.example (root)
Same changes as processor/.env.example for Phase 3 section.

## Environment Variable Naming Convention

**Pattern**: `PROCESSOR_<SECTION>__<FIELD_NAME>`

Where:
- `PROCESSOR_` is the prefix (removed by config crate)
- `<SECTION>` maps to the config struct (e.g., `OPENAI`, `ELASTICSEARCH`)
- `__` (double underscore) is the level separator
- `<FIELD_NAME>` can contain single underscores (e.g., `API_KEY`, `MAX_BATCH_SIZE`)

**Examples**:
```bash
PROCESSOR_OPENAI__API_KEY          → openai.api_key
PROCESSOR_OPENAI__MAX_BATCH_SIZE   → openai.max_batch_size
PROCESSOR_ELASTICSEARCH__URL       → elasticsearch.url
PROCESSOR_QDRANT__VECTOR_SIZE      → qdrant.vector_size
PROCESSOR_CHUNKING__DEFAULT_STRATEGY → chunking.default_strategy
```

## Testing
After rebuild:
```bash
docker-compose build processor
docker-compose up -d elasticsearch qdrant
docker-compose up processor
```

Expected output:
```
Starting Epic RAG Document Processor v0.1.0
Server: 0.0.0.0:8081
Initializing OpenAI embedder...
Initializing Elasticsearch storage...
Initializing Qdrant storage...
✓ All storage backends healthy
🚀 Server listening on 0.0.0.0:8081
```

## Key Takeaway
When using the `config` crate with nested structures, the separator character creates hierarchy levels. Use double underscores (`__`) to allow single underscores in field names while still maintaining proper nesting.
