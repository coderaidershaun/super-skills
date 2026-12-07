//! The `mcp` door: the tools as one MCP server on stdio, written on `rmcp` by hand with no macros,
//! so that the raw arguments of a call reach the tool and a bad argument stays a result.

mod door;
mod tools;

use std::process::ExitCode;

use rmcp::ServiceExt;
use rmcp::service::{QuitReason, ServerInitializeError};
use rmcp::transport::stdio;

use super::{Served, fail};
use crate::ServeOptions;
use door::Door;

/// The exit code of a server that could not run, and of wrong use of the command.
const FAILED: u8 = 1;
const WRONG_USE: u8 = 2;

/// Serves the four tools over MCP on stdio until stdin closes, then returns 0.
pub fn run(options: &ServeOptions) -> ExitCode {
    if options.only_given_libraries && options.libraries.is_empty() {
        return fail(
            "--only leaves no library; give at least one --library",
            WRONG_USE,
        );
    }
    let served = match Served::open(options) {
        Ok(served) => served,
        Err(error) => return fail(&error.to_string(), WRONG_USE),
    };
    // One thread, and tool runs that never await, so the answers leave in the order the
    // requests came.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    match runtime {
        Ok(runtime) => runtime.block_on(serve(Door::new(served))),
        Err(error) => fail(&format!("cannot start the async runtime: {error}"), FAILED),
    }
}

async fn serve(door: Door) -> ExitCode {
    match door.serve(stdio()).await {
        Ok(running) => match running.waiting().await {
            Ok(QuitReason::JoinError(error)) | Err(error) => {
                fail(&format!("the MCP server stopped: {error}"), FAILED)
            }
            // Closed at end of input, or cancelled; `QuitReason` may gain more such ends.
            Ok(_) => ExitCode::SUCCESS,
        },
        // A harness that closes stdin before its first request has simply stopped the server.
        Err(ServerInitializeError::ConnectionClosed(_)) => ExitCode::SUCCESS,
        Err(error) => fail(&format!("the MCP server stopped: {error}"), FAILED),
    }
}
