//! The examples of HttpRejectedPromiseSpec.php at php-http/httplug
//! 5cad731844891a4c282f3f3e1b582c46839d22f4. `let()` constructs the
//! promise with a `TransferException`; `shouldHaveType()` and
//! `shouldImplement()` are `instanceof`, `shouldReturn($this)` and
//! `shouldThrow($exception)` are `===`. The response is a Nyholm response
//! where upstream uses a Prophecy double.
//!
//! Upstream: php-http/httplug spec/Promise/HttpRejectedPromiseSpec.php

#![expect(
    clippy::disallowed_types,
    reason = "test code: a promise handle is an Arc"
)]

use std::sync::Arc;

use php_http_promise::{FULFILLED, PROMISE_INTERFACE, Promise, REJECTED, callback};
use php2rs_compatibility_tools::value::{PhpObject, Value};
use php2rs_php_http_httplug::exception::is_exception;
use php2rs_php_http_httplug::{HttpFulfilledPromise, HttpRejectedPromise, TransferException};

use super::{is_response, plain_exception, response, same};

fn transfer_exception() -> Value {
    TransferException::default().into_value()
}

fn subject(exception: Value) -> Arc<HttpRejectedPromise> {
    HttpRejectedPromise::new(exception).unwrap()
}

#[test]
fn it_is_initializable() {
    assert!(subject(transfer_exception()).instance_of(HttpRejectedPromise::CLASS));
}

#[test]
fn it_is_a_promise() {
    assert!(subject(transfer_exception()).instance_of(PROMISE_INTERFACE));
}

#[test]
fn it_returns_a_fulfilled_promise() {
    let promise = subject(transfer_exception())
        .then(None, Some(callback(|_| Ok(response()))))
        .unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(HttpFulfilledPromise::CLASS));
    assert_eq!(FULFILLED, promise.get_state().as_str());
    assert!(is_response(&promise.wait(true).unwrap()));
}

#[test]
fn it_returns_a_rejected_promise() {
    let exception = transfer_exception();
    let expected = exception.clone();
    let promise = subject(exception.clone())
        .then(
            None,
            Some(callback(move |received| {
                if same(&received, &expected) {
                    return Err(received);
                }
                Ok(Value::Null)
            })),
        )
        .unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(HttpRejectedPromise::CLASS));
    assert_eq!(REJECTED, promise.get_state().as_str());
    let thrown = promise.wait(true).unwrap_err();
    assert!(is_exception(&thrown));
    assert!(same(&exception, &thrown));
}

#[test]
fn it_returns_itself_when_no_on_rejected_callback_is_passed() {
    let subject = subject(transfer_exception());
    let promise = subject.then(None, None).unwrap();
    assert!(same(&subject.to_value(), &promise.to_value()));
}

#[test]
fn it_is_in_rejected_state() {
    assert_eq!(REJECTED, subject(transfer_exception()).get_state().as_str());
}

#[test]
fn it_returns_an_exception() {
    let exception = transfer_exception();
    let thrown = subject(exception.clone()).wait(true).unwrap_err();
    assert!(same(&exception, &thrown));
}

#[test]
fn it_does_not_unwrap_a_value() {
    assert!(subject(transfer_exception()).wait(false).is_ok());
}

#[test]
fn it_throws_not_http_exception() {
    let thrown = subject(transfer_exception())
        .then(None, Some(callback(|_| Err(plain_exception()))))
        .unwrap_err();
    assert!(matches!(&thrown, Value::Object(o) if o.class() == "Exception"));
}

#[test]
fn it_returns_a_promise_when_rejected() {
    let promise = subject(transfer_exception())
        .then(
            None,
            Some(callback(|_| {
                Ok(HttpFulfilledPromise::new(response())?.to_value())
            })),
        )
        .unwrap();

    assert!(promise.instance_of(PROMISE_INTERFACE));
    assert!(promise.instance_of(HttpFulfilledPromise::CLASS));
    assert_eq!(FULFILLED, promise.get_state().as_str());
    assert!(is_response(&promise.wait(true).unwrap()));
}
