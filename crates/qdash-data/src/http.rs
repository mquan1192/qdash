//! The one shared HTTP client (10 s timeout, no redirects, 1 MiB body cap,
//! TLS verified, `User-Agent: qdash/<version>`). Filled by task R0-11.
