//! The `mcp` door: the tools as one MCP server on stdio, written on `rmcp` by hand with no macros,
//! so that the raw arguments of a call reach the tool and a bad argument stays a result.

mod tools;

use std::io::{self, Write};
use std::process::ExitCode;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{QuitReason, RequestContext, ServerInitializeError};
use rmcp::transport::stdio;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use serde_json::Value;

use crate::ServeOptions;
use crate::tool::{Served, tool};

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

/// The MCP handler: the served libraries and the tools it lists, made once at start.
struct Door {
    served: Served,
    tools: Vec<Tool>,
}

impl Door {
    fn new(served: Served) -> Door {
        Door {
            served,
            tools: tools::list(),
        }
    }
}

impl ServerHandler for Door {
    fn get_info(&self) -> ServerConfig {
        let capabilities = ServerCapabilities::builder().enable_tools().build();
        ServerConfig::new(capabilities)
            .with_server_info(Implementation::new(
                "super-skills",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(tools::INSTRUCTIONS)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.tools.clone()))
    }

    /// The answer of a listed tool, or its refusal, is one JSON text block: the bytes that the
    /// `call` door prints. A name that is not listed is a protocol error, as MCP asks.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let is_listed = self.tools.iter().any(|tool| tool.name == request.name);
        if !is_listed {
            let message = format!("no tool {}", request.name);
            return Err(ErrorData::invalid_params(message, None));
        }
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let result = match tool(&self.served, &request.name, &arguments) {
            Ok(answer) => CallToolResult::success(vec![ContentBlock::text(answer.to_string())]),
            Err(refusal) => {
                let text = serde_json::to_string(&refusal).expect("a code and a message are JSON");
                CallToolResult::error(vec![ContentBlock::text(text)])
            }
        };
        Ok(result.into())
    }
}

/// One line on stderr for a server that cannot run.
fn fail(message: &str, code: u8) -> ExitCode {
    // The exit code says what happened; a closed stderr cannot change it.
    let _ = writeln!(io::stderr(), "error: {message}");
    ExitCode::from(code)
}
