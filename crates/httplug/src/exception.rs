//! Port of Http\Client\Exception: the interface every HTTPlug exception
//! implements (a PSR-18 `ClientExceptionInterface`), and the exception
//! classes.
//!
//! Upstream: php-http/httplug src/Exception.php src/Exception/RequestAwareTrait.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP request object is shared by the exception and its callers"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpObject, PhpString, Value};
use psr_http_client::ClientExceptionInterface;
use psr_http_message::{RequestInterface, ResponseInterface};

pub mod http_exception;
pub mod network_exception;
pub mod request_exception;
pub mod transfer_exception;

/// `Http\Client\Exception`.
pub const EXCEPTION_INTERFACE: &str = "Http\\Client\\Exception";

/// `Psr\Http\Client\ClientExceptionInterface`.
const CLIENT_EXCEPTION_INTERFACE: &str = "Psr\\Http\\Client\\ClientExceptionInterface";

/// A request an exception holds (`RequestAwareTrait`): the same object
/// `getRequest()` gives back.
pub type Request = Arc<dyn RequestInterface + Send + Sync>;

/// A response an exception holds ([`http_exception::HttpException`]):
/// the same object `getResponse()` gives back.
pub type Response = Arc<dyn ResponseInterface + Send + Sync>;

/// `Http\Client\Exception`: an HTTPlug exception.
pub trait Exception: ClientExceptionInterface + PhpObject {
    /// `getMessage()`.
    fn message(&self) -> &PhpString;

    /// `getCode()`.
    fn code(&self) -> i64;

    /// `getPrevious()`.
    fn previous(&self) -> Option<&Value>;
}

/// The classes and interfaces every HTTPlug exception is an instance of,
/// after its own.
const TRANSFER_ANCESTORS: &[&str] = &[
    transfer_exception::TransferException::CLASS,
    "RuntimeException",
    "Exception",
    "Throwable",
    "Stringable",
    EXCEPTION_INTERFACE,
    CLIENT_EXCEPTION_INTERFACE,
];

/// `instanceof $class` for a class whose own names are `own`.
fn instance_of(class: &str, own: &[&str]) -> bool {
    let class = class.trim_start_matches('\\');
    own.iter()
        .chain(TRANSFER_ANCESTORS)
        .any(|name| name.eq_ignore_ascii_case(class))
}

/// The methods of an exception class.
const EXCEPTION_METHODS: &[&str] = &[
    "__construct",
    "getMessage",
    "getCode",
    "getPrevious",
    "getFile",
    "getLine",
    "getTrace",
    "getTraceAsString",
    "__toString",
];

/// `getMessage()`, `getCode()` and `getPrevious()` as PHP methods.
fn call_exception_method(e: &dyn Exception, name: &str) -> Option<Value> {
    match name.to_ascii_lowercase().as_str() {
        "getmessage" => Some(Value::String(e.message().clone())),
        "getcode" => Some(Value::Int(e.code())),
        "getprevious" => Some(e.previous().cloned().unwrap_or(Value::Null)),
        _ => None,
    }
}

/// An exception class with a request: `NetworkException` and
/// `RequestException`, which differ in their PSR-18 interface.
macro_rules! request_exception_class {
    ($name:ident, $class:literal, $psr_const:literal, $psr_trait:ident, $as_psr:ident) => {
        #[doc = concat!("`", $class, "`.")]
        pub struct $name {
            message: php2rs_compatibility_tools::value::PhpString,
            request: $crate::exception::Request,
            previous: Option<php2rs_compatibility_tools::value::Value>,
        }

        impl $name {
            /// The fully qualified class name.
            pub const CLASS: &'static str = $class;

            /// `new X($message, $request, $previous)`: code 0; the
            /// previous exception is an `\Exception`.
            pub fn new(
                message: impl Into<php2rs_compatibility_tools::value::PhpString>,
                request: $crate::exception::Request,
                previous: Option<php2rs_compatibility_tools::value::Value>,
            ) -> Self {
                Self {
                    message: message.into(),
                    request,
                    previous,
                }
            }

            /// `getRequest()`: the request it was constructed with.
            pub const fn request(&self) -> &$crate::exception::Request {
                &self.request
            }

            /// The exception as a PHP object.
            pub fn into_value(self) -> php2rs_compatibility_tools::value::Value {
                php2rs_compatibility_tools::value::Value::new_object(self)
            }

            /// The exception a PHP object holds, if it is one.
            pub fn from_value(value: &php2rs_compatibility_tools::value::Value) -> Option<&Self> {
                value.as_object()?.downcast_ref()
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(
                    f,
                    "{}: {}",
                    Self::CLASS,
                    String::from_utf8_lossy(self.message.as_bytes())
                )
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Debug::fmt(self, f)
            }
        }

        impl std::error::Error for $name {}

        impl $crate::exception::Exception for $name {
            fn message(&self) -> &php2rs_compatibility_tools::value::PhpString {
                &self.message
            }

            fn code(&self) -> i64 {
                0
            }

            fn previous(&self) -> Option<&php2rs_compatibility_tools::value::Value> {
                self.previous.as_ref()
            }
        }

        impl psr_http_client::ClientExceptionInterface for $name {
            fn $as_psr(&self) -> Option<&dyn psr_http_client::$psr_trait> {
                Some(self)
            }
        }

        impl psr_http_client::$psr_trait for $name {
            fn get_request(&self) -> &dyn psr_http_message::RequestInterface {
                &*self.request
            }
        }

        impl php2rs_compatibility_tools::value::PhpObject for $name {
            fn class(&self) -> &str {
                Self::CLASS
            }

            fn properties(&self) -> php2rs_compatibility_tools::value::PhpArray {
                php2rs_compatibility_tools::value::PhpArray::new()
            }

            fn instance_of(&self, class: &str) -> bool {
                $crate::exception::instance_of(class, &[Self::CLASS, $psr_const])
            }

            fn methods(&self) -> Vec<String> {
                $crate::exception::EXCEPTION_METHODS
                    .iter()
                    .chain(&["getRequest"])
                    .map(|m| (*m).to_owned())
                    .collect()
            }

            fn call_method(
                &self,
                name: &str,
                _arguments: &[php2rs_compatibility_tools::value::Value],
            ) -> Option<
                Result<
                    php2rs_compatibility_tools::value::Value,
                    php2rs_compatibility_tools::value::Thrown,
                >,
            > {
                $crate::exception::call_exception_method(self, name).map(Ok)
            }
        }
    };
}

pub(crate) use request_exception_class;

/// `$value instanceof Http\Client\Exception`.
pub fn is_exception(value: &Value) -> bool {
    matches!(value, Value::Object(object) if object.instance_of(EXCEPTION_INTERFACE))
}
