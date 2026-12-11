//! Port of Http\Client\HttpClient: a PSR-18 client, kept for HTTPlug 1
//! compatibility.
//!
//! Upstream: php-http/httplug src/HttpClient.php

use psr_http_client::ClientInterface;
use psr_http_message::RequestInterface;

/// `Http\Client\HttpClient`.
pub const HTTP_CLIENT_INTERFACE: &str = "Http\\Client\\HttpClient";

/// `Http\Client\HttpClient`: a [`ClientInterface`].
pub trait HttpClient<R: RequestInterface + ?Sized = dyn RequestInterface>:
    ClientInterface<R>
{
}
