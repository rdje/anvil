//! `anvil-mcp` — the read-only MCP server binary (`AGENT-INTROSPECTION-MCP.4`).
//!
//! A thin transport shell over [`anvil::mcp::McpServer`]. By default it speaks
//! the MCP **stdio** transport: it reads newline-delimited JSON-RPC 2.0
//! messages from stdin, dispatches each through the pure server, and writes
//! each response as one JSON line to stdout (flushing per message, as the MCP
//! stdio transport requires).
//!
//! With `--http <addr>` (`AGENT-MCP-EXPANSION.4b`) it instead serves the same
//! dispatcher over a hand-rolled HTTP/1.1 POST transport (loopback by default).
//! All protocol logic — tools, resources, prompts, the content-addressed cache,
//! the HTTP framing — lives in `anvil::mcp` and is unit-tested there; this
//! binary is just the transport selection.
//!
//! It runs no external tools of its own and writes no files; it is a separate
//! target, so the default `anvil` build and the `--artifact dut` byte-identical
//! contract are unaffected.

use anvil::mcp;

fn main() -> std::io::Result<()> {
    // Keep launch options local to the transport binary.
    let mut args = std::env::args().skip(1);
    let mut http_addr: Option<String> = None;
    let mut generation_preview = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--http" => {
                http_addr = Some(args.next().ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "--http requires an address (a bare PORT or IP:PORT)",
                    )
                })?);
            }
            "--generation-preview" => generation_preview = true,
            "-h" | "--help" => {
                print_usage();
                return Ok(());
            }
            other => {
                eprintln!("anvil-mcp: unknown argument: {other}");
                print_usage();
                std::process::exit(2);
            }
        }
    }

    let server = if generation_preview {
        mcp::McpServer::generation_preview()
    } else {
        mcp::McpServer::new()
    };
    match http_addr {
        Some(arg) => {
            let (addr, non_loopback) = mcp::resolve_http_addr(&arg)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
            let token = std::env::var(mcp::HTTP_TOKEN_ENV).ok();
            let policy = match mcp::HttpPolicy::for_bind(addr, token) {
                Ok(policy) => policy,
                Err(refusal) => {
                    eprintln!("anvil-mcp: {refusal}");
                    std::process::exit(2);
                }
            };
            if non_loopback && !generation_preview {
                eprintln!(
                    "anvil-mcp: WARNING: serving {addr} beyond this machine. Clients must present \
                     the token, and this transport does not encrypt it, so put TLS in front."
                );
            }
            mcp::serve_http_with_server(addr, policy, server)
        }
        None => mcp::serve_stdio_with_server(server),
    }
}

fn print_usage() {
    eprintln!(
        "anvil-mcp — read-only MCP server for ANVIL\n\
         \n\
         USAGE:\n    \
         anvil-mcp                 speak JSON-RPC 2.0 over stdio (default)\n    \
         anvil-mcp --http <ADDR>   speak JSON-RPC 2.0 over HTTP POST; <ADDR> is a\n                              \
         bare PORT (binds 127.0.0.1:PORT, loopback) or IP:PORT.\n                           \
         A non-loopback address needs ANVIL_MCP_TOKEN set.\n    \
         anvil-mcp --generation-preview  restrict either transport to a small seeded DUT\n    \
         anvil-mcp --help          show this help"
    );
}
