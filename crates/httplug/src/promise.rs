//! The HTTPlug promises: already fulfilled with a PSR-7 response, or
//! already rejected with an HTTPlug exception.
//!
//! Their values are PHP values, as for every php-http-promise promise: the
//! response is an object that is `instanceof
//! Psr\Http\Message\ResponseInterface`, the exception one that is
//! `instanceof Http\Client\Exception`. A value of another type is PHP's
//! `\TypeError` (an `\Error`, so no promise catches it).
//!
//! Upstream: none

pub mod http_fulfilled_promise;
pub mod http_rejected_promise;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value};

/// `\TypeError` for an argument of the wrong type. PHP adds where the
/// call was made (`called in %s on line %d`), which Rust cannot know.
#[derive(Debug)]
struct TypeError(PhpString);

impl PhpObject for TypeError {
    fn class(&self) -> &'static str {
        "TypeError"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        ["TypeError", "Error", "Throwable", "Stringable"]
            .iter()
            .any(|name| name.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn methods(&self) -> Vec<String> {
        vec!["getMessage".to_owned(), "getCode".to_owned()]
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "getmessage" => Some(Ok(Value::String(self.0.clone()))),
            "getcode" => Some(Ok(Value::Int(0))),
            _ => None,
        }
    }
}

/// `$value instanceof $class` for an object.
fn is_instance_of(value: &Value, class: &str) -> bool {
    matches!(value, Value::Object(object)
        if object.class().eq_ignore_ascii_case(class) || object.instance_of(class))
}

/// The `\TypeError` of `$method(): Argument #1 ($parameter) must be of
/// type $class, <type> given`, as a thrown PHP value.
fn argument_type_error(method: &str, parameter: &str, class: &str, given: &Value) -> Value {
    let given = match given {
        Value::Object(object) => object.class().to_owned(),
        other => other.debug_type(),
    };
    Value::new_object(TypeError(PhpString::from(format!(
        "{method}(): Argument #1 (${parameter}) must be of type {class}, {given} given"
    ))))
}
