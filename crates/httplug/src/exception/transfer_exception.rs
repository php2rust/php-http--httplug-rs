//! Port of Http\Client\Exception\TransferException: the base class of
//! every HTTPlug exception (a `\RuntimeException`).
//!
//! Upstream: php-http/httplug src/Exception/TransferException.php

use std::{error, fmt};

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value};
use psr_http_client::ClientExceptionInterface;

use crate::exception::{EXCEPTION_METHODS, Exception, call_exception_method, instance_of};

/// `Http\Client\Exception\TransferException`: the base class of the errors of a
/// transfer.
#[derive(Default)]
pub struct TransferException {
    message: PhpString,
    code: i64,
    previous: Option<Value>,
}

impl TransferException {
    /// The fully qualified class name.
    pub const CLASS: &'static str = "Http\\Client\\Exception\\TransferException";

    /// `new TransferException($message, $code, $previous)`.
    pub fn new(message: impl Into<PhpString>, code: i64, previous: Option<Value>) -> Self {
        Self {
            message: message.into(),
            code,
            previous,
        }
    }

    /// The exception as a PHP object.
    pub fn into_value(self) -> Value {
        Value::new_object(self)
    }
}

impl fmt::Debug for TransferException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}",
            Self::CLASS,
            String::from_utf8_lossy(self.message.as_bytes())
        )
    }
}

impl fmt::Display for TransferException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl error::Error for TransferException {}

impl ClientExceptionInterface for TransferException {}

impl Exception for TransferException {
    fn message(&self) -> &PhpString {
        &self.message
    }

    fn code(&self) -> i64 {
        self.code
    }

    fn previous(&self) -> Option<&Value> {
        self.previous.as_ref()
    }
}

impl PhpObject for TransferException {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        instance_of(class, &[])
    }

    fn methods(&self) -> Vec<String> {
        EXCEPTION_METHODS.iter().map(|m| (*m).to_owned()).collect()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        call_exception_method(self, name).map(Ok)
    }
}
