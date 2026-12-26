//! The examples of HttpExceptionSpec.php at php-http/httplug
//! 5cad731844891a4c282f3f3e1b582c46839d22f4. `let()` constructs the
//! subject with `'message'`, a request and a response with status 500
//! (Prophecy doubles upstream, Nyholm messages here); `shouldHaveType()`
//! is `instanceof`, and `getResponse()->shouldReturn($response)` is `===`
//! on the response.
//!
//! Upstream: php-http/httplug spec/Exception/HttpExceptionSpec.php

#![expect(
    clippy::disallowed_types,
    reason = "test code: the shared request and response handles"
)]

use std::sync::Arc;

use nyholm_psr7::{Request, Response};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject};
use php2rs_php_http_httplug::exception::{
    Exception, Request as RequestHandle, Response as ResponseHandle,
};
use php2rs_php_http_httplug::{HttpException, RequestException};

fn request(uri: &str) -> RequestHandle {
    Arc::new(Request::create(b"GET", uri).unwrap())
}

fn response(status: i64) -> ResponseHandle {
    Arc::new(Response::new(status, &PhpArray::new(), None, b"1.1", None).unwrap())
}

fn subject(response: ResponseHandle) -> HttpException {
    HttpException::new("message", request("http://example.com"), response, None)
}

#[test]
fn it_is_initializable() {
    assert!(subject(response(500)).instance_of(HttpException::CLASS));
}

#[test]
fn it_is_a_request_exception() {
    let subject = subject(response(500));
    assert!(subject.instance_of(RequestException::CLASS));
    assert_eq!(500, subject.code());
}

#[test]
fn it_has_a_response() {
    let response = response(500);
    let subject = subject(response.clone());
    assert!(Arc::ptr_eq(&response, subject.response()));
}

#[test]
fn it_creates_an_http_exception() {
    let e = HttpException::create(request("/uri"), response(100), None);

    assert!(e.instance_of(HttpException::CLASS));
    assert_eq!(
        b"[url] /uri [http method] GET [status code] 100 [reason phrase] Continue",
        e.message().as_bytes()
    );
}
