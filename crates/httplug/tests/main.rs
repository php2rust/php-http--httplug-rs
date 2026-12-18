//! The phpspec specs of php-http/httplug, one module per spec class.
//!
//! Upstream: none

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code: a panic is a test failure"
)]

mod exception;
mod promise;
