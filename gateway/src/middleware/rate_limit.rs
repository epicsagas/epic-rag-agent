use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use governor::{
    clock::DefaultClock,
    state::{InMemoryState, NotKeyed},
    Quota, RateLimiter,
};
use std::{num::NonZeroU32, sync::Arc};

use crate::models::AppError;

pub type GovernorRateLimiter = Arc<RateLimiter<NotKeyed, InMemoryState, DefaultClock>>;

#[derive(Clone)]
pub struct RateLimitLayer {
    limiter: GovernorRateLimiter,
}

impl RateLimitLayer {
    pub fn new(requests_per_minute: u32) -> Self {
        let quota = Quota::per_minute(NonZeroU32::new(requests_per_minute).unwrap());
        let limiter = Arc::new(RateLimiter::direct(quota));

        Self { limiter }
    }

    pub fn limiter(&self) -> GovernorRateLimiter {
        self.limiter.clone()
    }
}

/// Rate limiting middleware
pub async fn rate_limit_middleware(
    State(limiter): State<GovernorRateLimiter>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Check rate limit
    limiter
        .check()
        .map_err(|_| AppError::RateLimitExceeded)?;

    Ok(next.run(req).await)
}
