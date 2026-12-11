//! Port of php-http/httplug: the HTTPlug client interfaces
//! (`HttpClient`, `HttpAsyncClient`) and exceptions.
//!
//! Exceptions are PHP objects (`PhpObject`), so a promise can be rejected
//! with one, and they implement the PSR-18 exception traits of
//! psr-http-client. A request is the shared handle [`exception::Request`].
//!
//! Not ported yet: `Exception\HttpException` and the `Promise\
//! HttpFulfilledPromise` and `Promise\HttpRejectedPromise` promises.
//!
//! php-http/httplug copyright (c) 2014 Eric GELOEN, (c) 2015 PHP HTTP
//! Team; MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod exception;
pub mod http_async_client;
pub mod http_client;

pub use exception::network_exception::NetworkException;
pub use exception::request_exception::RequestException;
pub use exception::transfer_exception::TransferException;
pub use http_async_client::HttpAsyncClient;
pub use http_client::HttpClient;
