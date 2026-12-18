//! The `qdash` binary. All logic lives in the library; see [`qdash::cli`].

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    qdash::cli::main(std::env::args_os().skip(1))
}
