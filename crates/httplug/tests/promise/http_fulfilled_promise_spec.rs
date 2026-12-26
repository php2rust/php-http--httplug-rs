//! The examples of HttpFulfilledPromiseSpec.php at php-http/httplug
//! 5cad731844891a4c282f3f3e1b582c46839d22f4. `let()` constructs the
//! promise with a response (a Prophecy double upstream, a Nyholm response
//! here); `shouldHaveType()` and `shouldImplement()` are `instanceof`,
//! `shouldReturn($this)` and `shouldThrow($exception)` are `===`.
//!
//! Upstream: php-http/httplug spec/Promise/HttpFulfilledPromiseSpec.php

#![expect(
    clippy::disallowed_types,
    reason = "test code: a promise handle is an Arc"
)]

use std::sync::Arc;

use php_http_promise::{FULFILLED, PROMISE_INTERFACE, Promise, REJECTED, callback};
use php2rs_compatibility_tools::value::{PhpObject, Value};
use php2rs_php_http_httplug::{HttpFulfilledPromise, HttpRejectedPromise, TransferException};

use super::{is_response, plain_exception, response, same};

fn subject() -> Arc<HttpFulfilledPromise> {
    HttpFulfilledPromise::new(response()).unwrap()
}

#[test]
fn it_is_initializable() {
    assert!(subject().instance_of(HttpFulfilledPromise::CLASS));
}

#[test]
fn it_is_a_promise() {
    assert!(subject().instance_of(PROMISE_INTERFACE));
}

#[test]
fn it_returns_a_http_fulfilled_promise() {
    let promise = subject().then(Some(callback(Ok)), None).unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(HttpFulfilledPromise::CLASS));
    assert_eq!(FULFILLED, promise.get_state().as_str());
    assert!(is_response(&promise.wait(true).unwrap()));
}

#[test]
fn it_returns_a_http_rejected_promise() {
    let exception = TransferException::default().into_value();
    let thrown = exception.clone();
    let promise = subject()
        .then(Some(callback(move |_| Err(thrown.clone()))), None)
        .unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(HttpRejectedPromise::CLASS));
    assert_eq!(REJECTED, promise.get_state().as_str());
    assert!(same(&exception, &promise.wait(true).unwrap_err()));
}

#[test]
fn it_returns_itself_when_no_on_fulfilled_callback_is_passed() {
    let subject = subject();
    let promise = subject.then(None, None).unwrap();
    assert!(same(&subject.to_value(), &promise.to_value()));
}

#[test]
fn it_is_in_fulfilled_state() {
    assert_eq!(FULFILLED, subject().get_state().as_str());
}

#[test]
fn it_has_a_response() {
    assert!(is_response(&subject().wait(true).unwrap()));
}

#[test]
fn it_does_not_unwrap_a_response() {
    assert!(!is_response(&subject().wait(false).unwrap()));
}

#[test]
fn it_throws_not_http_exception() {
    let thrown = subject()
        .then(Some(callback(|_| Err(plain_exception()))), None)
        .unwrap_err();
    assert!(matches!(&thrown, Value::Object(o) if o.class() == "Exception"));
}
