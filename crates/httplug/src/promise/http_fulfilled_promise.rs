//! Port of Http\Client\Promise\HttpFulfilledPromise: a promise already
//! fulfilled with a PSR-7 response.
//!
//! Upstream: php-http/httplug src/Promise/HttpFulfilledPromise.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle: `then()` without a callback returns the same instance"
)]

use std::fmt;
use std::sync::{Arc, Weak};

use php_http_promise::promise::{PROMISE_METHODS, call_promise_method, register_promise_type};
use php_http_promise::{Callback, PROMISE_INTERFACE, Promise, PromiseRef, State, Throws};
use php2rs_compatibility_tools::value as php_value;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use psr_http_message::RESPONSE_INTERFACE;

use crate::exception::is_exception;
use crate::promise::http_rejected_promise::HttpRejectedPromise;
use crate::promise::{argument_type_error, is_instance_of};

/// `Http\Client\Promise\HttpFulfilledPromise`: a promise that already has its
/// response.
pub struct HttpFulfilledPromise {
    response: Value,
    this: Weak<Self>,
}

impl HttpFulfilledPromise {
    /// The fully qualified class name.
    pub const CLASS: &'static str = "Http\\Client\\Promise\\HttpFulfilledPromise";

    /// `new HttpFulfilledPromise($response)`.
    ///
    /// # Errors
    ///
    /// A `\TypeError` when `response` is not a
    /// `Psr\Http\Message\ResponseInterface`.
    pub fn new(response: Value) -> Throws<Arc<Self>> {
        if !is_instance_of(&response, RESPONSE_INTERFACE) {
            return Err(argument_type_error(
                &format!("{}::__construct", Self::CLASS),
                "response",
                RESPONSE_INTERFACE,
                &response,
            ));
        }
        register_promise_type::<Self>();
        Ok(Arc::new_cyclic(|this| Self {
            response,
            this: this.clone(),
        }))
    }

    /// The promise a PHP value holds, if it is one.
    pub fn from_value(value: &Value) -> Option<&Self> {
        value.as_object()?.downcast_ref()
    }

    fn arc(&self) -> Option<Arc<Self>> {
        self.this.upgrade()
    }
}

impl fmt::Debug for HttpFulfilledPromise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Self::CLASS)
    }
}

impl Promise for HttpFulfilledPromise {
    /// `then($onFulfilled)`: itself without a callback; else a fulfilled
    /// promise of the response the callback returns, or a rejected one
    /// when it throws an `Http\Client\Exception`. Anything else it throws
    /// goes through, and so does the `\TypeError` for a result that is not
    /// a response.
    fn then(
        &self,
        on_fulfilled: Option<Callback>,
        _on_rejected: Option<Callback>,
    ) -> Throws<PromiseRef> {
        let Some(on_fulfilled) = on_fulfilled else {
            return match self.arc() {
                Some(this) => Ok(this),
                None => Ok(Self::new(self.response.clone())?),
            };
        };
        match on_fulfilled(self.response.clone()) {
            Ok(response) => Ok(Self::new(response)?),
            Err(e) if is_exception(&e) => Ok(HttpRejectedPromise::new(e)?),
            Err(e) => Err(e),
        }
    }

    fn get_state(&self) -> State {
        State::Fulfilled
    }

    /// `wait($unwrap)`: the response when unwrapping, else `null`.
    fn wait(&self, unwrap: bool) -> Throws<Value> {
        Ok(if unwrap {
            self.response.clone()
        } else {
            Value::Null
        })
    }

    fn to_value(&self) -> Value {
        self.arc()
            .map_or(Value::Null, |this| Value::Object(this as php_value::Object))
    }
}

impl PhpObject for HttpFulfilledPromise {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [Self::CLASS, PROMISE_INTERFACE]
            .iter()
            .any(|name| name.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn methods(&self) -> Vec<String> {
        PROMISE_METHODS.iter().map(|m| (*m).to_owned()).collect()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        call_promise_method(self, Self::CLASS, name, arguments)
    }
}
