//! The examples of NetworkExceptionSpec.php at php-http/httplug
//! 5cad731844891a4c282f3f3e1b582c46839d22f4. `let()` constructs the
//! subject with `'message'` and a request (a Prophecy double upstream, a
//! Nyholm request here); `shouldHaveType()` is `instanceof`, and
//! `getRequest()->shouldReturn($request)` is `===` on the request.
//!
//! Upstream: php-http/httplug spec/Exception/NetworkExceptionSpec.php

#![expect(
    clippy::disallowed_types,
    reason = "test code: the shared request handle"
)]

use std::ptr;
use std::sync::Arc;

use nyholm_psr7::Request;
use php2rs_compatibility_tools::value::PhpObject;
use php2rs_php_http_httplug::exception::Request as RequestHandle;
use php2rs_php_http_httplug::{NetworkException, RequestException, TransferException};
use psr_http_client::{ClientExceptionInterface, NetworkExceptionInterface};

fn request() -> RequestHandle {
    Arc::new(Request::create(b"GET", "http://example.com").unwrap())
}

fn subject(request: RequestHandle) -> NetworkException {
    NetworkException::new("message", request, None)
}

#[test]
fn it_is_initializable() {
    assert!(subject(request()).instance_of(NetworkException::CLASS));
}

#[test]
fn it_is_a_transfer_exception() {
    assert!(subject(request()).instance_of(TransferException::CLASS));
}

#[test]
fn it_implements_psr_network_exception_interface() {
    let subject = subject(request());
    assert!(subject.instance_of("Psr\\Http\\Client\\NetworkExceptionInterface"));
    assert!(subject.as_network_exception().is_some());
}

#[test]
fn it_does_not_implement_psr_request_exception_interface() {
    assert!(!subject(request()).instance_of("Psr\\Http\\Client\\RequestExceptionInterface"));
}

#[test]
fn it_is_not_a_request_exception() {
    assert!(!subject(request()).instance_of(RequestException::CLASS));
}

#[test]
fn it_has_a_request() {
    let request = request();
    let subject = subject(request.clone());
    assert!(ptr::addr_eq(
        &raw const *request,
        NetworkExceptionInterface::get_request(&subject)
    ));
}
