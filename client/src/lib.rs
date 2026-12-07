//! A small MCP client for `super-skills mcp`: it starts the binary as a child process and speaks
//! MCP to it over stdio, as an agent harness does, so a test or a Rust orchestrator can call a tool.

use std::error::Error;
use std::ffi::OsStr;
use std::fmt;
use std::process::{ExitStatus, Stdio};

use rmcp::model::CallToolRequestParams;
use rmcp::service::{ClientInitializeError, RunningService};
use rmcp::{RoleClient, ServiceError, ServiceExt};
use serde_json::Value;
use tokio::process::{Child, Command};

/// One running server child, after the MCP handshake.
pub struct Server {
    service: RunningService<RoleClient, ()>,
    child: Child,
}

/// What one tool call answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The text of the one text block of the result.
    pub text: String,
    /// The `isError` mark: true for a refusal.
    pub is_error: bool,
}

/// Why the client could not do what it was asked.
#[derive(Debug)]
pub enum ClientError {
    /// The child process could not be started.
    Spawn(std::io::Error),
    /// The MCP handshake with the child failed.
    Handshake(Box<ClientInitializeError>),
    /// A request got an MCP error, or no answer.
    Request(ServiceError),
    /// The arguments of a call are not a JSON object; MCP sends only an object.
    ArgumentsNotObject(Value),
    /// A tool result was not exactly one text block with no `structuredContent`; it holds the
    /// whole result as JSON.
    NotOneTextBlock(Value),
    /// The task that served the connection failed while it closed.
    Shutdown(tokio::task::JoinError),
    /// Waiting for the child process to exit failed.
    Wait(std::io::Error),
}

impl Server {
    /// Starts `program` with `arguments` (for example `mcp --only --library <folder>`) and runs
    /// the MCP `initialize` handshake over its stdin and stdout. Its stderr stays this process's.
    ///
    /// # Errors
    /// [`ClientError::Spawn`] or [`ClientError::Handshake`].
    pub async fn start<I, S>(
        program: impl AsRef<OsStr>,
        arguments: I,
    ) -> Result<Server, ClientError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(ClientError::Spawn)?;
        let stdin = child.stdin.take().expect("stdin was set to piped");
        let stdout = child.stdout.take().expect("stdout was set to piped");
        let service = ()
            .serve((stdout, stdin))
            .await
            .map_err(|error| ClientError::Handshake(Box::new(error)))?;
        Ok(Server { service, child })
    }

    /// The server's answer to `initialize`, as JSON: `protocolVersion`, `capabilities`,
    /// `serverInfo` and `instructions`.
    #[must_use]
    pub fn initialize_result(&self) -> Value {
        let info = self
            .service
            .peer_info()
            .expect("a started server has answered initialize");
        serde_json::to_value(&*info).expect("an initialize result is JSON")
    }

    /// The answer to `tools/list`, as JSON: an object with the list `tools`.
    ///
    /// # Errors
    /// [`ClientError::Request`].
    pub async fn list_tools(&self) -> Result<Value, ClientError> {
        let tools = self
            .service
            .list_tools(None)
            .await
            .map_err(ClientError::Request)?;
        Ok(serde_json::to_value(&tools).expect("a tool list is JSON"))
    }

    /// Calls the tool `name` with `arguments`, a JSON object.
    ///
    /// # Errors
    /// [`ClientError::ArgumentsNotObject`], [`ClientError::Request`] for an MCP error such as an
    /// unknown tool, or [`ClientError::NotOneTextBlock`].
    pub async fn call(&self, name: &str, arguments: Value) -> Result<Answer, ClientError> {
        let Value::Object(arguments) = arguments else {
            return Err(ClientError::ArgumentsNotObject(arguments));
        };
        let request = CallToolRequestParams::new(name.to_owned()).with_arguments(arguments);
        let result = self
            .service
            .call_tool(request)
            .await
            .map_err(ClientError::Request)?;
        let text = match result.content.as_slice() {
            [block] if result.structured_content.is_none() => block.as_text(),
            _ => None,
        };
        let Some(text) = text else {
            let result = serde_json::to_value(&result).expect("a tool result is JSON");
            return Err(ClientError::NotOneTextBlock(result));
        };
        Ok(Answer {
            text: text.text.clone(),
            is_error: result.is_error == Some(true),
        })
    }

    /// Closes the child's stdin, the end of input that stops a stdio server, and waits for the
    /// child to exit.
    ///
    /// # Errors
    /// [`ClientError::Shutdown`] or [`ClientError::Wait`].
    pub async fn stop(mut self) -> Result<ExitStatus, ClientError> {
        self.service.close().await.map_err(ClientError::Shutdown)?;
        self.child.wait().await.map_err(ClientError::Wait)
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::Spawn(error) => write!(formatter, "failed to start the server: {error}"),
            ClientError::Handshake(error) => write!(formatter, "MCP handshake failed: {error}"),
            ClientError::Request(error) => write!(formatter, "MCP request failed: {error}"),
            ClientError::ArgumentsNotObject(arguments) => {
                write!(
                    formatter,
                    "tool arguments must be a JSON object, got {arguments}"
                )
            }
            ClientError::NotOneTextBlock(result) => write!(
                formatter,
                "a tool result must be one text block with no structuredContent, got {result}"
            ),
            ClientError::Shutdown(error) => {
                write!(formatter, "failed to close the MCP connection: {error}")
            }
            ClientError::Wait(error) => {
                write!(formatter, "failed to wait for the server to exit: {error}")
            }
        }
    }
}

impl Error for ClientError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ClientError::Spawn(error) | ClientError::Wait(error) => Some(error),
            ClientError::Handshake(error) => Some(error.as_ref()),
            ClientError::Request(error) => Some(error),
            ClientError::Shutdown(error) => Some(error),
            ClientError::ArgumentsNotObject(_) | ClientError::NotOneTextBlock(_) => None,
        }
    }
}
