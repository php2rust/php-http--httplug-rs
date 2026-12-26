# Differences from PHP

This is the list of the known differences between `php2rs-php-http-httplug` and `php-http/httplug` 2.4.1.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `HttpFulfilledPromise` and the callbacks take a `ResponseInterface`, and `HttpRejectedPromise` takes an `Exception`. | They take a PHP value, which must be an object with that interface. Another value is the `\TypeError` of PHP, without the text `called in %s on line %d`. | The value of a promise is a PHP value. The port has no PHP file and line. | `http_fulfilled_promise_spec.rs`, `http_rejected_promise_spec.rs` |
| 2 | An exception class extends another (`HttpException`, `RequestException`, `TransferException`). | Each class is its own type. `instance_of()` knows the parents and the interfaces. | Rust has no class inheritance. | `exception/http_exception_spec.rs` |
| 3 | The exception has a file, a line and a stack trace. | It has none. | The port has no PHP call stack. | Types |
