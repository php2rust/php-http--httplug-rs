//! Port of Http\Client\Exception\HttpException: a `RequestException` for a
//! response with an error status code (4xx or 5xx); the code is the
//! response's status code.
//!
//! Upstream: php-http/httplug src/Exception/HttpException.php

use std::{error, fmt};

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value};
use psr_http_client::{ClientExceptionInterface, RequestExceptionInterface};
use psr_http_message::RequestInterface;

use crate::exception::request_exception::RequestException;
use crate::exception::{
    EXCEPTION_METHODS, Exception, Request, Response, call_exception_method, instance_of,
};

/// `Psr\Http\Client\RequestExceptionInterface`.
const PSR_REQUEST_EXCEPTION_INTERFACE: &str = "Psr\\Http\\Client\\RequestExceptionInterface";

/// `Http\Client\Exception\HttpException`: the server answered, but with an
/// error. It has the response.
pub struct HttpException {
    message: PhpString,
    code: i64,
    request: Request,
    response: Response,
    previous: Option<Value>,
}

impl HttpException {
    /// The fully qualified class name.
    pub const CLASS: &'static str = "Http\\Client\\Exception\\HttpException";

    /// `new HttpException($message, $request, $response, $previous)`: the
    /// code is the response's status code; the previous exception is an
    /// `\Exception`.
    pub fn new(
        message: impl Into<PhpString>,
        request: Request,
        response: Response,
        previous: Option<Value>,
    ) -> Self {
        Self {
            message: message.into(),
            code: response.get_status_code(),
            request,
            response,
            previous,
        }
    }

    /// `HttpException::create($request, $response, $previous)`: the
    /// message names the request target, the method, the status code and
    /// the reason phrase.
    pub fn create(request: Request, response: Response, previous: Option<Value>) -> Self {
        let mut message = b"[url] ".to_vec();
        message.extend_from_slice(request.get_request_target().as_bytes());
        message.extend_from_slice(b" [http method] ");
        message.extend_from_slice(request.get_method().as_bytes());
        message.extend_from_slice(b" [status code] ");
        message.extend_from_slice(response.get_status_code().to_string().as_bytes());
        message.extend_from_slice(b" [reason phrase] ");
        message.extend_from_slice(response.get_reason_phrase().as_bytes());
        Self::new(PhpString::from(message), request, response, previous)
    }

    /// `getRequest()`: the request it was constructed with.
    pub const fn request(&self) -> &Request {
        &self.request
    }

    /// `getResponse()`: the response it was constructed with.
    pub const fn response(&self) -> &Response {
        &self.response
    }

    /// The exception as a PHP object.
    pub fn into_value(self) -> Value {
        Value::new_object(self)
    }

    /// The exception a PHP object holds, if it is one.
    pub fn from_value(value: &Value) -> Option<&Self> {
        value.as_object()?.downcast_ref()
    }
}

impl fmt::Debug for HttpException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}",
            Self::CLASS,
            String::from_utf8_lossy(self.message.as_bytes())
        )
    }
}

impl fmt::Display for HttpException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl error::Error for HttpException {}

impl Exception for HttpException {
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

impl ClientExceptionInterface for HttpException {
    fn as_request_exception(&self) -> Option<&dyn RequestExceptionInterface> {
        Some(self)
    }
}

impl RequestExceptionInterface for HttpException {
    fn get_request(&self) -> &dyn RequestInterface {
        &*self.request
    }
}

impl PhpObject for HttpException {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        instance_of(
            class,
            &[
                Self::CLASS,
                RequestException::CLASS,
                PSR_REQUEST_EXCEPTION_INTERFACE,
            ],
        )
    }

    fn methods(&self) -> Vec<String> {
        EXCEPTION_METHODS
            .iter()
            .chain(&["getResponse", "create", "getRequest"])
            .map(|m| (*m).to_owned())
            .collect()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        call_exception_method(self, name).map(Ok)
    }
}
