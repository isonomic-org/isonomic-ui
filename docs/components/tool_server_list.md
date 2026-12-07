# Tool server list

The tool servers an assistant is connected to, each with where it stands, a
prompt to sign in or reconnect when it needs one, and a switch per tool.
One server opens at a time to show its tools and a switch for all of them;
a server that failed says what went wrong. A second layout shows every tool
in one list with a search field. Switches stay off limits until their
server is connected, and nothing changes on its own: your app hears every
switch, sign-in and reconnect, and passes the new state back.

## Installation

The list lives in the `isonomic-ui-extra` crate, next to the kit itself.

Cargo.toml

```toml
[dependencies]
isonomic-ui = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
isonomic-ui-extra = { git = "https://github.com/isonomic-org/isonomic-ui-kit" }
```

cargo add

```sh
cargo add isonomic-ui isonomic-ui-extra --git https://github.com/isonomic-org/isonomic-ui-kit
```

## Usage

Build the servers from your own state on every render and wire the
callbacks to your tool runtime. Here the view keeps which tools are on and
updates them from the switches.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_server_list::{
    ServerStatus, ServerTool, ToolServer, ToolServerList, Transport,
};

struct Connectors {
    search_on: bool,
    fetch_on: bool,
    calendar_status: ServerStatus,
}

impl Connectors {
    fn servers(&self) -> Vec<ToolServer> {
        vec![
            ToolServer::new("web", "Web", Transport::Http)
                .tool(
                    ServerTool::new("search", self.search_on)
                        .description("Search the web"),
                )
                .tool(ServerTool::new("fetch_page", self.fetch_on)),
            ToolServer::new("calendar", "Team calendar", Transport::Http)
                .status(self.calendar_status)
                .tool(ServerTool::new("free_slots", true)),
        ]
    }
}

impl Render for Connectors {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (one, all, sign_in) = (cx.entity(), cx.entity(), cx.entity());
        ToolServerList::new("connectors", self.servers())
            .default_expanded("web")
            .on_toggle_tool(move |flip, _, cx| {
                one.update(cx, |this, cx| {
                    match flip.tool.as_ref() {
                        "search" => this.search_on = flip.enabled,
                        "fetch_page" => this.fetch_on = flip.enabled,
                        _ => {}
                    }
                    cx.notify();
                })
            })
            .on_toggle_server(move |server, enabled, _, cx| {
                if server.as_ref() == "web" {
                    all.update(cx, |this, cx| {
                        this.search_on = enabled;
                        this.fetch_on = enabled;
                        cx.notify();
                    })
                }
            })
            .on_sign_in(move |_server, _, cx| {
                sign_in.update(cx, |this, cx| {
                    this.calendar_status = ServerStatus::Connecting;
                    cx.notify();
                })
            })
            .on_reconnect(|server, _, _| println!("restart {server}"))
    }
}
```

### Every tool in one list

`by_tool` swaps the servers for one list of every tool, grouped under its
server, with a search field that filters by tool name. `title` sets the
header's heading.

```rust
use isonomic_ui::*;
use isonomic_ui_extra::tool_server_list::{ToolServer, ToolServerList};

fn tool_finder(servers: Vec<ToolServer>) -> impl IntoElement {
    ToolServerList::new("tool-finder", servers)
        .title("All tools")
        .by_tool()
        .on_toggle_tool(|flip, _, _| {
            println!("{} on {}: {}", flip.tool, flip.server, flip.enabled)
        })
}
```

## Props

| Method | Type | Default | Description |
| --- | --- | --- | --- |
| `ToolServerList::new` | `(impl Into<ElementId>, Vec<ToolServer>)` | none | Creates the list from its id and the servers, in the order they show, grouped by server. |
| `title` | `impl Into<SharedString>` | `"Tool servers"` | The header's heading. |
| `by_tool` | none | grouped by server | Shows every tool in one searchable list instead. |
| `default_expanded` | `impl Into<SharedString>` | none open | The id of the server that is open at first. |
| `on_toggle_tool` | `Fn(&ToolSwitch, &mut Window, &mut App)` | none | Runs when one tool's switch flips. Switches only work while their server is connected. |
| `on_toggle_server` | `Fn(&SharedString, bool, &mut Window, &mut App)` | none | Runs with a server's id and the new state when the switch for all its tools flips. |
| `on_sign_in` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with a server's id when Sign in is pressed, on servers waiting for one. |
| `on_reconnect` | `Fn(&SharedString, &mut Window, &mut App)` | none | Runs with a server's id when Reconnect is pressed, on servers that failed. |

The list implements `Styled`. The data it takes:

```rust
use isonomic_ui_extra::tool_server_list::{
    ServerStatus, ServerTool, ToolServer, ToolSwitch, Transport,
};

// A server that failed shows its error under its name. `Stdio` is a
// program on this machine, `Http` a service over the network.
fn broken_printer() -> ToolServer {
    ToolServer::new("printer", "Label printer", Transport::Stdio)
        .status(ServerStatus::Failed)
        .error("printer did not answer within 10 s")
        .tool(
            ServerTool::new("print_label", true)
                .description("Print one shipping label"),
        )
}

// Every status the list knows.
const STATUSES: [ServerStatus; 4] = [
    ServerStatus::Connected,
    ServerStatus::Connecting,
    ServerStatus::NeedsSignIn,
    ServerStatus::Failed,
];

// What `on_toggle_tool` receives.
fn log_switch(flip: &ToolSwitch) -> String {
    format!("{}.{} -> {}", flip.server, flip.tool, flip.enabled)
}
```

Each status is written out as a word in its colour, such as "Needs
sign-in" or "Error", and each server's tag names its transport. The
module also exports `enabled_count`, `connected_count`,
`tool_count_label` ("3/4 tools"), `matching_tools` and
`attention_summary`, the rules behind the counts, the search and the
spoken summary of servers that need attention.

[Source of the list](https://github.com/isonomic-org/isonomic-ui-kit/blob/main/crates/extra/src/tool_server_list.rs).
