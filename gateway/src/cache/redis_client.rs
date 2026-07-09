use crate::cache::cache_types::CacheStats;
use crate::cache::circuit_breaker::{CircuitBreaker, CircuitBreakerState};
use anyhow::{Context, Result};
use redis::aio::ConnectionManager;
use redis::{AsyncCommands, Client};
use serde::{de::DeserializeOwned, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, warn};

/// Redis client with connection pooling and circuit breaker
#[derive(Clone)]
pub struct RedisClient {
    connection: ConnectionManager,
    circuit_breaker: CircuitBreaker,
    stats: Arc<RwLock<CacheStats>>,
}

impl RedisClient {
    /// Create a new Redis client
    pub async fn new(redis_url: &str) -> Result<Self> {
        let client = Client::open(redis_url)
            .with_context(|| format!("Failed to create Redis client with URL: {}", redis_url))?;

        let connection = ConnectionManager::new(client)
            .await
            .context("Failed to establish Redis connection")?;

        debug!("Redis connection established successfully");

        Ok(Self {
            connection,
            circuit_breaker: CircuitBreaker::new(),
            stats: Arc::new(RwLock::new(CacheStats::new())),
        })
    }

    /// Get a value from cache
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        // Check circuit breaker
        if !self.circuit_breaker.should_allow_request().await {
            warn!("Circuit breaker is open, bypassing cache for key: {}", key);
            self.stats.write().await.record_error();
            return Ok(None);
        }

        match self.get_internal::<T>(key).await {
            Ok(value) => {
                self.circuit_breaker.record_success().await;
                if value.is_some() {
                    self.stats.write().await.record_hit();
                    debug!("Cache HIT for key: {}", key);
                } else {
                    self.stats.write().await.record_miss();
                    debug!("Cache MISS for key: {}", key);
                }
                Ok(value)
            }
            Err(e) => {
                error!("Redis GET error for key {}: {}", key, e);
                self.circuit_breaker.record_failure().await;
                self.stats.write().await.record_error();
                Ok(None) // Return None on error, don't propagate
            }
        }
    }

    /// Internal get without circuit breaker logic
    async fn get_internal<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let mut conn = self.connection.clone();

        let value: Option<String> = conn
            .get(key)
            .await
            .context("Failed to execute GET command")?;

        match value {
            Some(json) => {
                let parsed: T =
                    serde_json::from_str(&json).context("Failed to deserialize cached value")?;
                Ok(Some(parsed))
            }
            None => Ok(None),
        }
    }

    /// Set a value in cache with TTL (in seconds)
    pub async fn set<T: Serialize>(&self, key: &str, value: &T, ttl_seconds: u64) -> Result<()> {
        // Check circuit breaker
        if !self.circuit_breaker.should_allow_request().await {
            warn!(
                "Circuit breaker is open, skipping cache write for key: {}",
                key
            );
            return Ok(()); // Don't fail the operation, just skip caching
        }

        match self.set_internal(key, value, ttl_seconds).await {
            Ok(_) => {
                self.circuit_breaker.record_success().await;
                debug!("Cache SET for key: {} (TTL: {}s)", key, ttl_seconds);
                Ok(())
            }
            Err(e) => {
                error!("Redis SET error for key {}: {}", key, e);
                self.circuit_breaker.record_failure().await;
                self.stats.write().await.record_error();
                Ok(()) // Don't propagate error, caching is optional
            }
        }
    }

    /// Internal set without circuit breaker logic
    async fn set_internal<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl_seconds: u64,
    ) -> Result<()> {
        let mut conn = self.connection.clone();

        let json = serde_json::to_string(value).context("Failed to serialize value")?;

        // Annotate the return type as () so we don't rely on never-type
        // fallback, which is a hard error on recent toolchains.
        let _: () = conn
            .set_ex(key, json, ttl_seconds)
            .await
            .context("Failed to execute SETEX command")?;

        Ok(())
    }

    /// Delete a value from cache
    pub async fn delete(&self, key: &str) -> Result<()> {
        // Check circuit breaker
        if !self.circuit_breaker.should_allow_request().await {
            warn!(
                "Circuit breaker is open, skipping cache delete for key: {}",
                key
            );
            return Ok(());
        }

        match self.delete_internal(key).await {
            Ok(_) => {
                self.circuit_breaker.record_success().await;
                debug!("Cache DELETE for key: {}", key);
                Ok(())
            }
            Err(e) => {
                error!("Redis DELETE error for key {}: {}", key, e);
                self.circuit_breaker.record_failure().await;
                self.stats.write().await.record_error();
                Ok(()) // Don't propagate error
            }
        }
    }

    /// Internal delete without circuit breaker logic
    async fn delete_internal(&self, key: &str) -> Result<()> {
        let mut conn = self.connection.clone();

        let _: () = conn
            .del(key)
            .await
            .context("Failed to execute DEL command")?;

        Ok(())
    }

    /// Delete multiple keys matching a pattern
    pub async fn delete_pattern(&self, pattern: &str) -> Result<u64> {
        // Check circuit breaker
        if !self.circuit_breaker.should_allow_request().await {
            warn!("Circuit breaker is open, skipping pattern delete");
            return Ok(0);
        }

        match self.delete_pattern_internal(pattern).await {
            Ok(count) => {
                self.circuit_breaker.record_success().await;
                debug!("Cache DELETE pattern: {} (deleted {} keys)", pattern, count);
                Ok(count)
            }
            Err(e) => {
                error!("Redis DELETE pattern error for {}: {}", pattern, e);
                self.circuit_breaker.record_failure().await;
                self.stats.write().await.record_error();
                Ok(0)
            }
        }
    }

    /// Internal delete pattern without circuit breaker logic
    async fn delete_pattern_internal(&self, pattern: &str) -> Result<u64> {
        let mut conn = self.connection.clone();

        // Use SCAN to find keys matching pattern
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(pattern)
            .query_async(&mut conn)
            .await
            .context("Failed to execute KEYS command")?;

        if keys.is_empty() {
            return Ok(0);
        }

        // Delete all matching keys
        let count = keys.len() as u64;
        let _: () = conn.del(&keys).await.context("Failed to delete keys")?;

        Ok(count)
    }

    /// Check if a key exists
    pub async fn exists(&self, key: &str) -> Result<bool> {
        // Check circuit breaker
        if !self.circuit_breaker.should_allow_request().await {
            return Ok(false);
        }

        match self.exists_internal(key).await {
            Ok(exists) => {
                self.circuit_breaker.record_success().await;
                Ok(exists)
            }
            Err(e) => {
                error!("Redis EXISTS error for key {}: {}", key, e);
                self.circuit_breaker.record_failure().await;
                Ok(false)
            }
        }
    }

    /// Internal exists without circuit breaker logic
    async fn exists_internal(&self, key: &str) -> Result<bool> {
        let mut conn = self.connection.clone();

        let exists: bool = conn
            .exists(key)
            .await
            .context("Failed to execute EXISTS command")?;

        Ok(exists)
    }

    /// Get remaining TTL for a key (in seconds)
    pub async fn ttl(&self, key: &str) -> Result<i64> {
        // Check circuit breaker
        if !self.circuit_breaker.should_allow_request().await {
            return Ok(-2); // Key does not exist
        }

        let mut conn = self.connection.clone();

        let ttl: i64 = conn
            .ttl(key)
            .await
            .context("Failed to execute TTL command")?;

        Ok(ttl)
    }

    /// Ping Redis to check connection health
    pub async fn ping(&self) -> Result<bool> {
        let mut conn = self.connection.clone();

        let response: String = redis::cmd("PING")
            .query_async(&mut conn)
            .await
            .context("Failed to execute PING command")?;

        Ok(response == "PONG")
    }

    /// Get current circuit breaker state
    pub async fn circuit_breaker_state(&self) -> CircuitBreakerState {
        self.circuit_breaker.state().await
    }

    /// Get cache statistics
    pub async fn stats(&self) -> CacheStats {
        self.stats.read().await.clone()
    }

    /// Reset cache statistics
    pub async fn reset_stats(&self) {
        *self.stats.write().await = CacheStats::new();
    }

    /// Flush all keys in the database (use with caution!)
    pub async fn flush_all(&self) -> Result<()> {
        warn!("FLUSHALL command executed - all cache data will be deleted");

        let mut conn = self.connection.clone();

        let _: () = redis::cmd("FLUSHALL")
            .query_async(&mut conn)
            .await
            .context("Failed to execute FLUSHALL command")?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests require a running Redis instance
    // Run with: docker run -d -p 6379:6379 redis:7-alpine

    async fn get_test_client() -> RedisClient {
        RedisClient::new("redis://127.0.0.1:6379")
            .await
            .expect("Failed to create test Redis client")
    }

    #[tokio::test]
    #[ignore] // Requires Redis running
    async fn test_redis_ping() {
        let client = get_test_client().await;
        let result = client.ping().await;
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[tokio::test]
    #[ignore] // Requires Redis running
    async fn test_redis_set_and_get() {
        let client = get_test_client().await;
        let key = "test:set_get";
        let value = "Hello Redis";

        // Set value
        client.set(key, &value, 60).await.unwrap();

        // Get value
        let result: Option<String> = client.get(key).await.unwrap();
        assert_eq!(result, Some(value.to_string()));

        // Cleanup
        client.delete(key).await.unwrap();
    }

    #[tokio::test]
    #[ignore] // Requires Redis running
    async fn test_redis_get_nonexistent() {
        let client = get_test_client().await;
        let key = "test:nonexistent";

        let result: Option<String> = client.get(key).await.unwrap();
        assert_eq!(result, None);
    }

    #[tokio::test]
    #[ignore] // Requires Redis running
    async fn test_redis_delete() {
        let client = get_test_client().await;
        let key = "test:delete";
        let value = "Delete me";

        // Set value
        client.set(key, &value, 60).await.unwrap();

        // Verify exists
        assert!(client.exists(key).await.unwrap());

        // Delete
        client.delete(key).await.unwrap();

        // Verify deleted
        assert!(!client.exists(key).await.unwrap());
    }

    #[tokio::test]
    #[ignore] // Requires Redis running
    async fn test_redis_ttl() {
        let client = get_test_client().await;
        let key = "test:ttl";
        let value = "TTL test";

        // Set with 10 second TTL
        client.set(key, &value, 10).await.unwrap();

        // Check TTL
        let ttl = client.ttl(key).await.unwrap();
        assert!(ttl > 0 && ttl <= 10);

        // Cleanup
        client.delete(key).await.unwrap();
    }

    #[tokio::test]
    #[ignore] // Requires Redis running
    async fn test_redis_stats() {
        let client = get_test_client().await;
        client.reset_stats().await;

        let key = "test:stats";

        // Miss
        let _: Option<String> = client.get(key).await.unwrap();

        // Set
        client.set(key, &"value", 60).await.unwrap();

        // Hit
        let _: Option<String> = client.get(key).await.unwrap();

        let stats = client.stats().await;
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);

        // Cleanup
        client.delete(key).await.unwrap();
    }
}
