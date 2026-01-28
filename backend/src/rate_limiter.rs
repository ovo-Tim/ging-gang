use chrono::{DateTime, Timelike, Utc};
use dashmap::DashMap;
use std::time::Duration;

#[derive(Debug, Clone)]
struct UserUsage {
    minute_count: usize,
    minute_window_start: DateTime<Utc>,
    day_count: usize,
    day_start: DateTime<Utc>,
}

impl UserUsage {
    fn new() -> Self {
        let now = Utc::now();
        let today_start = now
            .with_hour(0)
            .and_then(|t| t.with_minute(0))
            .and_then(|t| t.with_second(0))
            .and_then(|t| t.with_nanosecond(0))
            .unwrap();

        Self {
            minute_count: 0,
            minute_window_start: now,
            day_count: 0,
            day_start: today_start,
        }
    }

    fn reset_minute_if_needed(&mut self, now: DateTime<Utc>, window: Duration) {
        if now
            .signed_duration_since(self.minute_window_start)
            .num_seconds()
            >= window.as_secs() as i64
        {
            self.minute_count = 0;
            self.minute_window_start = now;
        }
    }

    fn reset_day_if_needed(&mut self, now: DateTime<Utc>) {
        let today_start = now
            .with_hour(0)
            .and_then(|t| t.with_minute(0))
            .and_then(|t| t.with_second(0))
            .and_then(|t| t.with_nanosecond(0))
            .unwrap();

        if now >= today_start && today_start != self.day_start {
            self.day_count = 0;
            self.day_start = today_start;
        }
    }
}

pub struct RateLimiter {
    user_usage: DashMap<i32, UserUsage>,
    max_per_minute: usize,
    max_per_day: usize,
    minute_window: Duration,
}

impl RateLimiter {
    pub fn new(max_per_minute: usize, max_per_day: usize) -> Self {
        Self {
            user_usage: DashMap::new(),
            max_per_minute,
            max_per_day,
            minute_window: Duration::from_secs(60),
        }
    }

    pub fn check_rate_limit(&self, user_id: i32) -> Result<(), RateLimitError> {
        let now_utc = Utc::now();

        let mut user_usage = self
            .user_usage
            .entry(user_id)
            .or_insert_with(UserUsage::new);

        // Reset counters if window expired (O(1) operation)
        user_usage.reset_minute_if_needed(now_utc, self.minute_window);
        user_usage.reset_day_if_needed(now_utc);

        // Check limits
        if user_usage.minute_count >= self.max_per_minute {
            return Err(RateLimitError::MinuteLimitExceeded {
                limit: self.max_per_minute,
            });
        }

        if user_usage.day_count >= self.max_per_day {
            return Err(RateLimitError::DayLimitExceeded {
                limit: self.max_per_day,
            });
        }

        // Increment counters
        user_usage.minute_count += 1;
        user_usage.day_count += 1;

        Ok(())
    }

    pub fn get_remaining_requests(&self, user_id: i32) -> (usize, usize) {
        let now_utc = Utc::now();

        let mut user_usage = self
            .user_usage
            .entry(user_id)
            .or_insert_with(UserUsage::new);

        user_usage.reset_minute_if_needed(now_utc, self.minute_window);
        user_usage.reset_day_if_needed(now_utc);

        let remaining_minute = self.max_per_minute.saturating_sub(user_usage.minute_count);
        let remaining_day = self.max_per_day.saturating_sub(user_usage.day_count);

        (remaining_minute, remaining_day)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RateLimitError {
    MinuteLimitExceeded { limit: usize },
    DayLimitExceeded { limit: usize },
}

impl std::fmt::Display for RateLimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RateLimitError::MinuteLimitExceeded { limit } => {
                write!(
                    f,
                    "Rate limit exceeded: maximum {} requests per minute",
                    limit
                )
            }
            RateLimitError::DayLimitExceeded { limit } => {
                write!(f, "Rate limit exceeded: maximum {} requests per day", limit)
            }
        }
    }
}

impl std::error::Error for RateLimitError {}

/// IP-based rate limiter for registration and other pre-authentication endpoints
pub struct IpRateLimiter {
    ip_usage: DashMap<String, UserUsage>,
    max_per_minute: usize,
    max_per_day: usize,
    minute_window: Duration,
}

impl IpRateLimiter {
    pub fn new(max_per_minute: usize, max_per_day: usize) -> Self {
        Self {
            ip_usage: DashMap::new(),
            max_per_minute,
            max_per_day,
            minute_window: Duration::from_secs(60),
        }
    }

    pub fn check_rate_limit(&self, ip_address: &str) -> Result<(), RateLimitError> {
        let now_utc = Utc::now();

        let mut ip_usage = self
            .ip_usage
            .entry(ip_address.to_string())
            .or_insert_with(UserUsage::new);

        // Reset counters if window expired (O(1) operation)
        ip_usage.reset_minute_if_needed(now_utc, self.minute_window);
        ip_usage.reset_day_if_needed(now_utc);

        // Check limits
        if ip_usage.minute_count >= self.max_per_minute {
            return Err(RateLimitError::MinuteLimitExceeded {
                limit: self.max_per_minute,
            });
        }

        if ip_usage.day_count >= self.max_per_day {
            return Err(RateLimitError::DayLimitExceeded {
                limit: self.max_per_day,
            });
        }

        // Increment counters
        ip_usage.minute_count += 1;
        ip_usage.day_count += 1;

        Ok(())
    }

    pub fn get_remaining_requests(&self, ip_address: &str) -> (usize, usize) {
        let now_utc = Utc::now();

        let mut ip_usage = self
            .ip_usage
            .entry(ip_address.to_string())
            .or_insert_with(UserUsage::new);

        ip_usage.reset_minute_if_needed(now_utc, self.minute_window);
        ip_usage.reset_day_if_needed(now_utc);

        let remaining_minute = self.max_per_minute.saturating_sub(ip_usage.minute_count);
        let remaining_day = self.max_per_day.saturating_sub(ip_usage.day_count);

        (remaining_minute, remaining_day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minute_rate_limit() {
        let limiter = RateLimiter::new(3, 100);
        let user_id = 1;

        // Should allow 3 requests
        assert!(limiter.check_rate_limit(user_id).is_ok());
        assert!(limiter.check_rate_limit(user_id).is_ok());
        assert!(limiter.check_rate_limit(user_id).is_ok());

        // 4th request should fail
        assert!(matches!(
            limiter.check_rate_limit(user_id),
            Err(RateLimitError::MinuteLimitExceeded { .. })
        ));
    }

    #[test]
    fn test_day_rate_limit() {
        let limiter = RateLimiter::new(100, 3);
        let user_id = 2;

        // Should allow 3 requests
        assert!(limiter.check_rate_limit(user_id).is_ok());
        assert!(limiter.check_rate_limit(user_id).is_ok());
        assert!(limiter.check_rate_limit(user_id).is_ok());

        // 4th request should fail
        assert!(matches!(
            limiter.check_rate_limit(user_id),
            Err(RateLimitError::DayLimitExceeded { .. })
        ));
    }

    #[test]
    fn test_multiple_users() {
        let limiter = RateLimiter::new(2, 100);

        // Each user should have their own limit
        assert!(limiter.check_rate_limit(1).is_ok());
        assert!(limiter.check_rate_limit(1).is_ok());
        assert!(limiter.check_rate_limit(1).is_err());

        assert!(limiter.check_rate_limit(2).is_ok());
        assert!(limiter.check_rate_limit(2).is_ok());
        assert!(limiter.check_rate_limit(2).is_err());
    }

    #[test]
    fn test_remaining_requests() {
        let limiter = RateLimiter::new(5, 100);
        let user_id = 3;

        // Initially should have all requests remaining
        assert_eq!(limiter.get_remaining_requests(user_id), (5, 100));

        // Make 2 requests
        assert!(limiter.check_rate_limit(user_id).is_ok());
        assert!(limiter.check_rate_limit(user_id).is_ok());

        // Should have 3 remaining for minute
        assert_eq!(limiter.get_remaining_requests(user_id), (3, 98));
    }
}
