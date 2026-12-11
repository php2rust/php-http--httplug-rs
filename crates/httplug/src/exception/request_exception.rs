//! Port of Http\Client\Exception\RequestException: the request is invalid
//! and cannot be sent (a PSR-18 `RequestExceptionInterface`).
//!
//! Upstream: php-http/httplug src/Exception/RequestException.php

crate::exception::request_exception_class!(
    RequestException,
    "Http\\Client\\Exception\\RequestException",
    "Psr\\Http\\Client\\RequestExceptionInterface",
    RequestExceptionInterface,
    as_request_exception
);
