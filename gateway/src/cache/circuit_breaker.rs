use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{Duration, Instant};
use tracing::{info, warn};

/// Circuit breaker states
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CircuitBreakerState {
    /// Normal operation - requests pass through
    Closed,
    /// Too many failures - requests bypass cache
    Open,
    /// Testing if service recovered
    HalfOpen,
}

/// Circuit breaker for Redis cache with automatic recovery
#[derive(Clone)]
pub struct CircuitBreaker {
    state: Arc<RwLock<CircuitBreakerState>>,
    failure_count: Arc<AtomicU64>,
    success_count: Arc<AtomicU64>,
    last_failure_time: Arc<RwLock<Option<Instant>>>,
    config: CircuitBreakerConfig,
}

#[derive(Debug, Clone)]
pub struct CircuitBreakerConfig {
    /// Number of consecutive failures before opening circuit
    pub failure_threshold: u64,
    /// Time to wait before attempting recovery (in seconds)
    pub timeout_seconds: u64,
    /// Number of consecutive successes needed to close circuit from half-open
    pub success_threshold: u64,
}

impl Default for CircuitBreakerConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 5,
            timeout_seconds: 30,
            success_threshold: 2,
        }
    }
}

impl CircuitBreaker {
    /// Create a new circuit breaker with default config
    pub fn new() -> Self {
        Self::with_config(CircuitBreakerConfig::default())
    }

    /// Create a new circuit breaker with custom config
    pub fn with_config(config: CircuitBreakerConfig) -> Self {
        Self {
            state: Arc::new(RwLock::new(CircuitBreakerState::Closed)),
            failure_count: Arc::new(AtomicU64::new(0)),
            success_count: Arc::new(AtomicU64::new(0)),
            last_failure_time: Arc::new(RwLock::new(None)),
            config,
        }
    }

    /// Get current circuit breaker state
    pub async fn state(&self) -> CircuitBreakerState {
        self.state.read().await.clone()
    }

    /// Check if request should be allowed through
    pub async fn should_allow_request(&self) -> bool {
        let state = self.state.read().await.clone();

        match state {
            CircuitBreakerState::Closed => true,
            CircuitBreakerState::Open => {
                // Check if timeout has elapsed
                if self.should_attempt_reset().await {
                    self.transition_to_half_open().await;
                    true
                } else {
                    false
                }
            }
            CircuitBreakerState::HalfOpen => true,
        }
    }

    /// Record a successful request
    pub async fn record_success(&self) {
        let state = self.state.read().await.clone();

        match state {
            CircuitBreakerState::Closed => {
                // Reset failure count on success
                self.failure_count.store(0, Ordering::Relaxed);
            }
            CircuitBreakerState::HalfOpen => {
                let success_count = self.success_count.fetch_add(1, Ordering::Relaxed) + 1;

                if success_count >= self.config.success_threshold {
                    self.transition_to_closed().await;
                }
            }
            CircuitBreakerState::Open => {
                // Should not happen, but reset if it does
                warn!("Recorded success while circuit breaker is open");
            }
        }
    }

    /// Record a failed request
    pub async fn record_failure(&self) {
        let state = self.state.read().await.clone();

        match state {
            CircuitBreakerState::Closed => {
                let failure_count = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;

                if failure_count >= self.config.failure_threshold {
                    self.transition_to_open().await;
                }
            }
            CircuitBreakerState::HalfOpen => {
                // Any failure in half-open state returns to open
                self.transition_to_open().await;
            }
            CircuitBreakerState::Open => {
                // Already open, update last failure time
                *self.last_failure_time.write().await = Some(Instant::now());
            }
        }
    }

    /// Check if enough time has passed to attempt reset
    async fn should_attempt_reset(&self) -> bool {
        if let Some(last_failure) = *self.last_failure_time.read().await {
            let elapsed = Instant::now() - last_failure;
            elapsed >= Duration::from_secs(self.config.timeout_seconds)
        } else {
            false
        }
    }

    /// Transition to Open state
    async fn transition_to_open(&self) {
        let mut state = self.state.write().await;
        if *state != CircuitBreakerState::Open {
            warn!("Circuit breaker transitioning to OPEN state");
            *state = CircuitBreakerState::Open;
            *self.last_failure_time.write().await = Some(Instant::now());
            self.success_count.store(0, Ordering::Relaxed);
        }
    }

    /// Transition to HalfOpen state
    async fn transition_to_half_open(&self) {
        let mut state = self.state.write().await;
        if *state != CircuitBreakerState::HalfOpen {
            info!("Circuit breaker transitioning to HALF_OPEN state (testing recovery)");
            *state = CircuitBreakerState::HalfOpen;
            self.failure_count.store(0, Ordering::Relaxed);
            self.success_count.store(0, Ordering::Relaxed);
        }
    }

    /// Transition to Closed state
    async fn transition_to_closed(&self) {
        let mut state = self.state.write().await;
        if *state != CircuitBreakerState::Closed {
            info!("Circuit breaker transitioning to CLOSED state (recovered)");
            *state = CircuitBreakerState::Closed;
            self.failure_count.store(0, Ordering::Relaxed);
            self.success_count.store(0, Ordering::Relaxed);
            *self.last_failure_time.write().await = None;
        }
    }

    /// Get current failure count
    pub fn failure_count(&self) -> u64 {
        self.failure_count.load(Ordering::Relaxed)
    }

    /// Get current success count
    pub fn success_count(&self) -> u64 {
        self.success_count.load(Ordering::Relaxed)
    }
}

impl Default for CircuitBreaker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_circuit_breaker_starts_closed() {
        let breaker = CircuitBreaker::new();
        assert_eq!(breaker.state().await, CircuitBreakerState::Closed);
        assert!(breaker.should_allow_request().await);
    }

    #[tokio::test]
    async fn test_circuit_breaker_opens_after_failures() {
        let config = CircuitBreakerConfig {
            failure_threshold: 3,
            timeout_seconds: 1,
            success_threshold: 2,
        };
        let breaker = CircuitBreaker::with_config(config);

        // Record failures
        breaker.record_failure().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Closed);

        breaker.record_failure().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Closed);

        breaker.record_failure().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Open);
        assert!(!breaker.should_allow_request().await);
    }

    #[tokio::test]
    async fn test_circuit_breaker_resets_failure_count_on_success() {
        let breaker = CircuitBreaker::new();

        breaker.record_failure().await;
        breaker.record_failure().await;
        assert_eq!(breaker.failure_count(), 2);

        breaker.record_success().await;
        assert_eq!(breaker.failure_count(), 0);
    }

    #[tokio::test]
    async fn test_circuit_breaker_half_open_to_closed() {
        let config = CircuitBreakerConfig {
            failure_threshold: 2,
            timeout_seconds: 1,
            success_threshold: 2,
        };
        let breaker = CircuitBreaker::with_config(config);

        // Open circuit
        breaker.record_failure().await;
        breaker.record_failure().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Open);

        // Wait for timeout
        tokio::time::sleep(Duration::from_millis(1100)).await;

        // Should transition to half-open
        assert!(breaker.should_allow_request().await);
        assert_eq!(breaker.state().await, CircuitBreakerState::HalfOpen);

        // Record successes to close
        breaker.record_success().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::HalfOpen);

        breaker.record_success().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Closed);
    }

    #[tokio::test]
    async fn test_circuit_breaker_half_open_to_open_on_failure() {
        let config = CircuitBreakerConfig {
            failure_threshold: 2,
            timeout_seconds: 1,
            success_threshold: 2,
        };
        let breaker = CircuitBreaker::with_config(config);

        // Open circuit
        breaker.record_failure().await;
        breaker.record_failure().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Open);

        // Wait for timeout
        tokio::time::sleep(Duration::from_millis(1100)).await;

        // Transition to half-open
        assert!(breaker.should_allow_request().await);
        assert_eq!(breaker.state().await, CircuitBreakerState::HalfOpen);

        // Record failure - should go back to open
        breaker.record_failure().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Open);
    }

    #[tokio::test]
    async fn test_circuit_breaker_does_not_open_before_timeout() {
        let config = CircuitBreakerConfig {
            failure_threshold: 2,
            timeout_seconds: 10,
            success_threshold: 2,
        };
        let breaker = CircuitBreaker::with_config(config);

        // Open circuit
        breaker.record_failure().await;
        breaker.record_failure().await;
        assert_eq!(breaker.state().await, CircuitBreakerState::Open);

        // Should not allow request before timeout
        assert!(!breaker.should_allow_request().await);
        assert_eq!(breaker.state().await, CircuitBreakerState::Open);
    }
}
