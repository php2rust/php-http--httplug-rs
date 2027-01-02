//! An unofficial Rust port of
//! [php-http/httplug](https://github.com/php-http/httplug) 2.4.1: the HTTPlug
//! interfaces of synchronous and asynchronous HTTP clients, with their errors and
//! promises.
//!
//! ```
//! # use php_http_promise as php2rs_php_http_promise;
//! # use psr_http_message as php2rs_php_fig_http_message;
//! use php2rs_php_fig_http_message::RequestInterface;
//! use php2rs_php_http_httplug::HttpAsyncClient;
//! use php2rs_php_http_promise::{PromiseRef, Throws};
//!
//! /// Sends all the requests and does not wait for the responses.
//! fn send_all<R: RequestInterface>(
//!     client: &dyn HttpAsyncClient<R>,
//!     requests: &[R],
//! ) -> Throws<Vec<PromiseRef>> {
//!     requests
//!         .iter()
//!         .map(|request| client.send_async_request(request))
//!         .collect()
//! }
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/php-http--httplug-rs/blob/main/docs/differences.md
//!
//! Exceptions are PHP objects (`PhpObject`), so a promise can be rejected
//! with one, and they implement the exception traits of
//! PSR-18. A request is the shared handle [`exception::Request`],
//! a response [`exception::Response`]. The promises
//! ([`HttpFulfilledPromise`], [`HttpRejectedPromise`]) are
//! php2rs-php-http-promise promises.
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
