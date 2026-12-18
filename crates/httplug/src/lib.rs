//! Port of php-http/httplug: the HTTPlug client interfaces
//! (`HttpClient`, `HttpAsyncClient`), exceptions and promises.
//!
//! Exceptions are PHP objects (`PhpObject`), so a promise can be rejected
//! with one, and they implement the PSR-18 exception traits of
//! psr-http-client. A request is the shared handle [`exception::Request`],
//! a response [`exception::Response`]. The promises
//! ([`HttpFulfilledPromise`], [`HttpRejectedPromise`]) are php-http-promise
//! promises.
//!
//! php-http/httplug copyright (c) 2014 Eric GELOEN, (c) 2015 PHP HTTP
//! Team; MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod exception;
pub mod http_async_client;
pub mod http_client;
pub mod promise;

pub use exception::http_exception::HttpException;
pub use exception::network_exception::NetworkException;
pub use exception::request_exception::RequestException;
pub use exception::transfer_exception::TransferException;
pub use http_async_client::HttpAsyncClient;
pub use http_client::HttpClient;
pub use promise::http_fulfilled_promise::HttpFulfilledPromise;
pub use promise::http_rejected_promise::HttpRejectedPromise;
