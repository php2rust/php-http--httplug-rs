//! The specs of spec/Promise, and what they share: a PSR-7 response and
//! a plain `\Exception` as PHP values.
//!
//! Upstream: none

mod http_fulfilled_promise_spec;
mod http_rejected_promise_spec;

use std::{fmt, ptr};

use nyholm_psr7::Response;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use psr_http_message::RESPONSE_INTERFACE;

/// A PSR-7 response as a PHP object (a Prophecy double of
/// `ResponseInterface` upstream).
struct ResponseObject(
    #[expect(dead_code, reason = "the specs only check the response's type")] Response,
);

impl fmt::Debug for ResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Response::CLASS)
    }
}

impl PhpObject for ResponseObject {
    fn class(&self) -> &'static str {
        Response::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class.trim_start_matches('\\') == RESPONSE_INTERFACE
    }
}

/// A response.
fn response() -> Value {
    Value::new_object(ResponseObject(Response::create()))
}

/// `$value instanceof ResponseInterface`.
fn is_response(value: &Value) -> bool {
    matches!(value, Value::Object(object) if object.instance_of(RESPONSE_INTERFACE))
}

/// A PHP `\Exception`, which no HTTPlug promise catches.
#[derive(Debug)]
struct PlainException;

impl PhpObject for PlainException {
    fn class(&self) -> &'static str {
        "Exception"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(class.trim_start_matches('\\'), "Exception" | "Throwable")
    }
}

/// `new \Exception()`.
fn plain_exception() -> Value {
    Value::new_object(PlainException)
}

/// `$a === $b` for objects.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => ptr::addr_eq(&raw const **a, &raw const **b),
        _ => false,
    }
}
