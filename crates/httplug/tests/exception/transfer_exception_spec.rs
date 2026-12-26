//! The examples of TransferExceptionSpec.php at php-http/httplug
//! 5cad731844891a4c282f3f3e1b582c46839d22f4. The subject is constructed
//! with no arguments; `shouldHaveType()` and `shouldImplement()` are
//! `instanceof`.
//!
//! Upstream: php-http/httplug spec/Exception/TransferExceptionSpec.php

use php2rs_compatibility_tools::value::PhpObject;
use php2rs_php_http_httplug::TransferException;
use php2rs_php_http_httplug::exception::EXCEPTION_INTERFACE;

#[test]
fn it_is_a_runtime_exception() {
    assert!(TransferException::default().instance_of("RuntimeException"));
}

#[test]
fn it_is_an_exception() {
    assert!(TransferException::default().instance_of(EXCEPTION_INTERFACE));
}
