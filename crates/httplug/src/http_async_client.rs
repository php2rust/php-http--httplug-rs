//! Port of Http\Client\HttpAsyncClient: sends a PSR-7 request in an
//! asynchronous way.
//!
//! Upstream: php-http/httplug src/HttpAsyncClient.php

use php_http_promise::{PromiseRef, Throws};
use psr_http_message::RequestInterface;

/// `Http\Client\HttpAsyncClient`.
pub const HTTP_ASYNC_CLIENT_INTERFACE: &str = "Http\\Client\\HttpAsyncClient";

/// `Http\Client\HttpAsyncClient`: sends a request and gives a promise of the
/// response.
pub trait HttpAsyncClient<R: RequestInterface + ?Sized = dyn RequestInterface> {
    /// `sendAsyncRequest($request)`: a promise of the PSR-7 response, or
    /// of an [`Exception`](crate::exception) on failure.
    ///
    /// # Errors
    ///
    /// The `\Exception` for a request that cannot be sent at all.
    fn send_async_request(&self, request: &R) -> Throws<PromiseRef>;
}
