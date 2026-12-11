//! Port of Http\Client\Exception\NetworkException: the request cannot be
//! completed because of network issues (a PSR-18
//! `NetworkExceptionInterface`).
//!
//! Upstream: php-http/httplug src/Exception/NetworkException.php

crate::exception::request_exception_class!(
    NetworkException,
    "Http\\Client\\Exception\\NetworkException",
    "Psr\\Http\\Client\\NetworkExceptionInterface",
    NetworkExceptionInterface,
    as_network_exception
);
