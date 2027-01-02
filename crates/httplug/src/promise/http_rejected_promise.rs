//! Port of Http\Client\Promise\HttpRejectedPromise: a promise already
//! rejected with an HTTPlug exception.
//!
//! Upstream: php-http/httplug src/Promise/HttpRejectedPromise.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object is a handle: `then()` without a callback returns the same instance"
)]

use std::fmt;
use std::sync::{Arc, Weak};

use php_http_promise::promise::{PROMISE_METHODS, call_promise_method, register_promise_type};
use php_http_promise::{
    Callback, PROMISE_INTERFACE, Promise, PromiseRef, State, Throws, as_promise,
};
use php2rs_compatibility_tools::value as php_value;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::exception::{EXCEPTION_INTERFACE, is_exception};
use crate::promise::argument_type_error;
use crate::promise::http_fulfilled_promise::HttpFulfilledPromise;

/// `Http\Client\Promise\HttpRejectedPromise`: a promise that already has its
/// exception.
pub struct HttpRejectedPromise {
    exception: Value,
    this: Weak<Self>,
}

impl HttpRejectedPromise {
    /// The fully qualified class name.
    pub const CLASS: &'static str = "Http\\Client\\Promise\\HttpRejectedPromise";

    /// `new HttpRejectedPromise($exception)`.
    ///
    /// # Errors
    ///
    /// A `\TypeError` when `exception` is not an `Http\Client\Exception`.
    pub fn new(exception: Value) -> Throws<Arc<Self>> {
        if !is_exception(&exception) {
            return Err(argument_type_error(
                &format!("{}::__construct", Self::CLASS),
                "exception",
                EXCEPTION_INTERFACE,
                &exception,
            ));
        }
        register_promise_type::<Self>();
        Ok(Arc::new_cyclic(|this| Self {
            exception,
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

impl fmt::Debug for HttpRejectedPromise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Self::CLASS)
    }
}

impl Promise for HttpRejectedPromise {
    /// `then(null, $onRejected)`: itself without a callback; else the
    /// promise the callback returns, a fulfilled promise of the response
    /// it returns, or a rejected one when it throws an
    /// `Http\Client\Exception`. Anything else it throws goes through, and
    /// so does the `\TypeError` for a result that is not a response.
    fn then(
        &self,
        _on_fulfilled: Option<Callback>,
        on_rejected: Option<Callback>,
    ) -> Throws<PromiseRef> {
        let Some(on_rejected) = on_rejected else {
            return match self.arc() {
                Some(this) => Ok(this),
                None => Ok(Self::new(self.exception.clone())?),
            };
        };
        match on_rejected(self.exception.clone()) {
            Ok(result) => match as_promise(&result) {
                Some(promise) => Ok(promise),
                None => Ok(HttpFulfilledPromise::new(result)?),
            },
            Err(e) if is_exception(&e) => Ok(Self::new(e)?),
            Err(e) => Err(e),
        }
    }

    fn get_state(&self) -> State {
        State::Rejected
    }

    /// `wait($unwrap)`: throws the exception when unwrapping, else `null`.
    fn wait(&self, unwrap: bool) -> Throws<Value> {
        if unwrap {
            Err(self.exception.clone())
        } else {
            Ok(Value::Null)
        }
    }

    fn to_value(&self) -> Value {
        self.arc()
            .map_or(Value::Null, |this| Value::Object(this as php_value::Object))
    }
}

impl PhpObject for HttpRejectedPromise {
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
