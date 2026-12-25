/// `RetryOptions`. Swift's `shouldRetry` closure isn't bound, because its
/// parameter is an AsyncHTTPClient response. Without it, a client retries only
/// requests that fail without a response, not those that return a server error.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RetryOptions {
  pub max_retries: isize,
  /// In nanoseconds.
  pub retry_interval: u64,
}

impl RetryOptions {
  /// `RetryOptions(maxRetries:retryInterval:)`.
  pub fn new(max_retries: isize, retry_interval: u64) -> Self {
    Self {
      max_retries,
      retry_interval,
    }
  }
}
