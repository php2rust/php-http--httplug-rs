<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-http-httplug

An unofficial Rust port of
[php-http/httplug](https://github.com/php-http/httplug) 2.4.1: the HTTPlug
interfaces of synchronous and asynchronous HTTP clients, with their errors and
promises.

[Documentation](https://docs.rs/php2rs-php-http-httplug) ·
[Source](https://github.com/php2rust/php-http--httplug-rs/tree/main/crates/httplug) ·
[Original PHP package](https://github.com/php-http/httplug)

```toml
[dependencies]
php2rs-php-http-httplug = "0.1.0"
php2rs-php-fig-http-message = "0.1.0"
php2rs-php-http-promise = "0.1.0"
```

```rust
use php2rs_php_fig_http_message::RequestInterface;
use php2rs_php_http_httplug::HttpAsyncClient;
use php2rs_php_http_promise::{PromiseRef, Throws};

/// Sends all the requests and does not wait for the responses.
fn send_all<R: RequestInterface>(
    client: &dyn HttpAsyncClient<R>,
    requests: &[R],
) -> Throws<Vec<PromiseRef>> {
    requests
        .iter()
        .map(|request| client.send_async_request(request))
        .collect()
}
```

Not affiliated with or endorsed by the PHP HTTP Team. MIT, as the original:
see LICENSE and LICENSE-UPSTREAM for the licenses and copyright notices.

## Status

| Upstream | Rust | Specs |
|---|---|---|
| `Exception`, `Exception\RequestAwareTrait` | `exception.rs` | (interface, trait) |
| `Exception\TransferException` | `exception/transfer_exception.rs` | TransferExceptionSpec 2/2 |
| `Exception\NetworkException` | `exception/network_exception.rs` | NetworkExceptionSpec 6/6 |
| `Exception\RequestException` | `exception/request_exception.rs` | RequestExceptionSpec 6/6 |
| `HttpClient`, `HttpAsyncClient` | `http_client.rs`, `http_async_client.rs` | (interfaces) |
| `Exception\HttpException` | `exception/http_exception.rs` | HttpExceptionSpec 4/4 |
| `Promise\HttpFulfilledPromise` | `promise/http_fulfilled_promise.rs` | HttpFulfilledPromiseSpec 9/9 |
| `Promise\HttpRejectedPromise` | `promise/http_rejected_promise.rs` | HttpRejectedPromiseSpec 10/10 |

`parity/php-http/httplug.tsv`: 37 spec examples, 37 ported.
Upstream tests with phpspec, so the parity manifest lists the `it_*`
examples of `spec/` (`oracle/manifest.php`), and each Rust test has the
example's name. The specs construct the exceptions with a Nyholm request
(nyholm-psr7, a dev-dependency) where upstream uses a Prophecy double.

## Rust shape

- Each exception class is a type and a PHP object (`PhpObject`), so a
  promise can be rejected with one: `into_value()`, `from_value()`.
  `instance_of()` knows its parents (`TransferException`,
  `\RuntimeException`, `\Exception`) and interfaces (`Http\Client\Exception`
  and the PSR-18 ones). They implement psr-http-client's exception traits.
- The request is a shared handle (`exception::Request`, an `Arc`), so
  `getRequest()` gives back the same object; `HttpException`'s response is
  one too (`exception::Response`), and its code is the response's status
  code.
- `HttpFulfilledPromise` and `HttpRejectedPromise` are php-http-promise
  promises (`Promise`, PHP objects, known to `as_promise()`). Their values
  are PHP values: the response is an object that is `instanceof
  Psr\Http\Message\ResponseInterface` (symfony-rs's `Psr7ResponseObject`,
  say), the exception an `Http\Client\Exception`. A value of another type
  is PHP's `\TypeError` (`Err`, never caught by a promise); its message
  lacks PHP's `called in %s on line %d`. As upstream, `then()` catches only
  an `Http\Client\Exception`; any other exception goes through as `Err`.
- `HttpAsyncClient::send_async_request()` returns a php-http-promise
  `PromiseRef`, or the thrown `\Exception` as `Err`.
