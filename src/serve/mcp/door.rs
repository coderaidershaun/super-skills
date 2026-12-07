//! The handler of the `mcp` door: it shows a harness the server and its tools, and answers each
//! call of a listed tool with the bytes that the `call` door prints.

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::Value;

use super::tools;
use crate::serve::{Served, tool};

/// The MCP handler: the served libraries and the tools it lists, made once at start.
pub(super) struct Door {
    served: Served,
    tools: Vec<Tool>,
}

impl Door {
    pub(super) fn new(served: Served) -> Door {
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
            Err(refusal) => CallToolResult::error(vec![ContentBlock::text(refusal.to_json())]),
        };
        Ok(result.into())
    }
}
