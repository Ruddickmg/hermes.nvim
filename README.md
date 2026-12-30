# Hermes

An [ACP (Agent Client Protocol)](https://agentclientprotocol.com) client designed for integration with Neovim. 

<a href="https://github.com/sponsors/Ruddickmg"><img src="https://img.shields.io/badge/%E2%9D%A4%EF%B8%8F-Support%20this%20project-ff69b4?style=for-the-badge" /></a> <a href="https://neovim.io"><img src="https://img.shields.io/badge/Neovim-0.11%2B-green?style=for-the-badge&logo=neovim" /></a> <a href="https://circleci.com/gh/Ruddickmg/hermes.nvim"><img src="https://img.shields.io/circleci/build/github/Ruddickmg/hermes.nvim?style=for-the-badge&logo=circleci" /></a> <a href="https://codecov.io/gh/Ruddickmg/hermes.nvim"><img src="https://img.shields.io/codecov/c/github/Ruddickmg/hermes.nvim?style=for-the-badge&logo=codecov" /></a>

## 📋 Overview

Hermes is a messaging layer for Neovim. It has no built-in UI, instead it provides APIs and hooks for building your own workflow while routing client-agent communication.

Hermes focuses on:
- APIs for making requests to AI Assistants (prompt, connect, authenticate, etc)
- Hooks into requests from AI assistants that require responses (permission requests, access requests, etc)
- Autocommands for updates on communication between the user (client) and assistant (agent) 

## ✨ Features

- [x] Full implementation of ACP Client (Built on the official [Rust ACP Sdk](https://github.com/agentclientprotocol/rust-sdk))
- [x] Support for all registered ACP Agents ([Full list here](https://agentclientprotocol.com/get-started/agents))
- [x] Configurable capabilities (filesystem, terminal, etc)
- [x] Autocommands for messages/notifications
- [x] Communication over Stdio, TCP, Socket, and HTTP protocols
- [x] Neovim 0.12 progress integration via `nvim_echo` with `kind="progress"`
- [x] Luarocks integration
- [x] NixOS intgration

### ⚙️ Requirements

- Neovim 0.11 or later

### 💻 Supported Platforms

Binaries are available for:

- **Linux:** x86_64, aarch64 (arm64)
- **macOS:** x86_64, arm64
- **Windows:** x86_64

> [!NOTE]
> Hermes will automatically detect and download a pre-built binary for supported platforms.
>
> You can disable this if you would prefer to [build from source](#-building-from-source)
> ```lua
> -- Will have to set up manually with `:Hermes build` or build manually from source
> require("hermes").setup({ 
>   download = {
>     auto = false,
>   },
> })
> ```

## 📦 Installation

**vim.pack** (v0.12+)
```lua
vim.pack.add({ "Ruddickmg/hermes.nvim" })
```

**lazy.nvim**
```lua
{
  "Ruddickmg/hermes.nvim",
  config = function()
    require("hermes").setup()
  end
}
```

**rocks.nvim**
```vim
:Rocks install hermes.nvim
```

**NixOS**

Hermes can be installed to nix directly as a flake or via `nixpkgs.vimPlugins.hermes-nvim`.

```nix
programs.nixvim = {
  extraPlugins = [ pkgs.vimPlugins.hermes-nvim ];
};
```

## ⌨️ Commands

Open the most recent log file in a new tab (read-only, cursor at the end). The buffer's filetype follows your `log.file.format` configuration — JSON logs open as `jsonl` (newline-delimited JSON).
```vim
:Hermes log
```

Fetch the latest release from GitHub and replaces the current binary.
```vim
:Hermes update
```
> Triggers [Progress](#progress) autocommand while downloading

Download the currently configured version.
```vim
:Hermes install
```
> Triggers [Progress](#progress) autocommand while downloading

Remove the binary. Run `:Hermes install` or use Hermes API to re-download.
```vim
:Hermes clean
```

Compile from source (requires Rust toolchain). Runs asynchronously without blocking Neovim.
```vim
:Hermes build
```

Cancel an in-progress source build. Shows warning if no build is running.
```vim
:Hermes cancel
```

## 🔌 API

Hermes exposes the following functions for sending requests to AI assistants.

> [!WARNING]
> Methods marked “Optional” are implemented by Hermes but are not mandatory for agent implementations.

### ⚙️ Setup

Configure Hermes plugin settings.

```lua
local hermes = require("hermes")
local LogFormat = hermes.LogFormat

-- Basic usage with no arguments (uses all defaults)
hermes.setup()

-- Configure specific permissions
hermes.setup({
  permissions = {
    fs_write_access = true,
    terminal_access = true,
  }
})

-- Full configuration defaults
hermes.setup({
  download = {
    version = "latest", -- specify which hermes release to use
    auto = true, -- automatically download pre-built binary (set to false to build manually), defaults to false on Nixos environments
    timeout = 60, -- timeout in seconds for download
  },
  root_markers = { ".git" }, -- used to detect the project root by matching file names in the root directory
  permissions = {
    fs_write_access = true,      -- Allow file writes to the agent 
    fs_read_access = true,       -- Allow file reads to the agent 
    terminal_access = true,      -- Allow terminal access to the agent 
    request_permissions = true,  -- Allow agent to send permission requests 
    send_notifications = true,  -- Allow the agent to send notifications 
    elicitation = {
      form = true, -- Allow the agent to send form elicitation requests
      url = true, -- Allow the agent to send URL elicitation requests
      reject_unknown_elicitation_values = false, -- Reject responses for unknown/future elicitation property types
    },
  },
  distributions = { -- path to distributions
    uvx = true, -- allows installing agents via UVX (default: true, false in Nix environments)
    npx = true, -- allows installing agents via NPX (default: true, false in Nix environments)
    binary = { -- configuration for binary behavior
      path = vim.fn.stdpath('state') .. "/nvim/hermes/binaries", -- path where binaries will be downloaded to
      enabled = true, -- allows installing agents via binary (default: true, false in Nix environments)
    },
  },
  terminal = {
    delete = true,    -- Auto-delete terminals on exit
    enabled = true,    -- Enable terminal functionality
    buffered = true,   -- Buffer terminal output 
  },
  buffer = {
    auto_save = false,  -- Auto-save modified files after writing to them 
  },
  session = {
    store_history = true,  -- Store session history locally when agent does not support load_session
  },
  log = {
    -- send logs to stdio
    stdio = {
      -- only logs of the set value and above will be sent
      level = vim.log.levels.OFF or "off",
      -- logs  stdio logs will be formatted with the selected format 
      format = LogFormat.compact,
      -- show ansi symbols
      show_ansi = false,
    },
    -- send logs to Neovim "notify"
    notification = {
      level = vim.log.levels.ERROR or "error",
      show_ansi = false, -- show ansi symbols
      format = LogFormat.compact,
    },
    -- send logs to Neovim ":messages"
    message = {
      level = vim.log.levels.OFF or "off",
      show_ansi = false, -- show ansi symbols
      format = LogFormat.compact,
    },
    -- send logs to log files
    file = {
      level = vim.log.levels.OFF or "off",
      format = LogFormat.json,
      path = vim.fn.stdpath('state') .. "/nvim/hermes/logs", -- path to log file(s)
      name = "hermes.log", -- name of log file
      show_ansi = false, -- show ansi symbols
      max_size = 10485760, -- 10mb in bytes
      max_files = 5, -- Max log files to generate
    },
  },
  progress = {
    cmdline = false, -- Show progress messages in cmdline (0.12+ only)
    update_frequency = 150 -- how often to poll the download for progress in milliseconds
  },
  agents = { -- User-defined agent connections to add to the agents list, keyed by agent id.
    opencode = { -- matching ids with an agent from the ACP registry will override the registered agent.
      command = "opencode", -- command to run for stdio connections
      args = { "acp" },     -- command arguments
      icon = "~/icons/opencode.svg", -- HTTP(S) URL or local path to an SVG icon (optional)
      description = "Some custom description",
    },
  },
})
```

> [!NOTE]
> - `setup()` does not have to be called, hermes will operate off of defaults without it
> - Configuration changes are applied immediately
> - Multiple `setup()` calls merge configurations - only specified fields are updated
> - All unspecified fields preserve their existing values

### 🤖 Agents

This method retrieves a list of available agents to choose from.

```lua
local hermes = require("hermes")

-- get list of agents
hermes.agents()

-- example with config options
hermes.agents({
  update = true, -- pull down the most up to date list from the ACP registry (will use last downloaded/pre-bundled registry if false)
  url = "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json", -- URL to pull ACP registry from
})
```

> **Triggers:**
>   - [AgentList](#agentslist) autocommand upon completion.
>   - [Progress](#progress) autocommand if the `update` option is enabled (for registry download progress)

### 🔗 Connect

This method allows you to connect to an agent, it takes the agent name and the protocol for the connection (defaults to `stdio`).

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local Protocol = hermes.Protocol
local Distribution = hermes.Distribution

-- connect to pre-defined agent
hermes.connect("github-copilot-cli")

-- configure protocol
hermes.connect("opencode", {
  protocol = Protocol.http,
})

-- configure distribution
hermes.connect("kilo", {
  -- Some agents have multiple different distributions; you can specify which to use.
  distribution = Distribution.binary, -- "binary", "npx", and/or "uvx"
})

-- connect to custom agent (not pre-defined)
hermes.connect(
  "my-claude", -- this will be the key you use for other methods (disconnect for example) 
  {
    protocol = Protocol.socket, -- optional (Defaults to "stdio")
    command = "claude-acp",
    args = { "--socket", "/tmp/claude.sock" },
  }
)

-- connect to TCP socket
hermes.connect(
  "copilot",
  {
    protocol = Protocol.tcp,
    host = "localhost",
    port = 8080,
  }
)

--example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.AgentList,
  callback = function(args)
    ---@type HermesAgentList
    local data = args.data
    local agent = table.remove(data.agents) -- select auth method id somehow

    hermes.connect(agent.id, {
      distribution = table.remove(agent.distributions), -- select distribution somehow
    })
  end,
})
```

> **Triggers:**
>   - [ConnectionInitialized](#connectioninitialized) autocommand upon completion.
>   - [Progress](#progress) autocommand if the `distributions.binary.enabled` configuration is enabled (reports binary download progress)

### 🔌 Disconnect

Below are examples of how you can disconnect from agent(s).

```lua
local hermes = require("hermes")

-- disconnect from a single agent
hermes.disconnect("copilot");

-- disconnect from a list of agents
hermes.disconnect({ "copilot", "opencode" })

-- disconnect from all agents
hermes.disconnect()
```


### 🚪 Logout

Below are examples of how you can log out from agent(s).

```lua
local hermes = require("hermes")

-- logout a single agent
hermes.logout("copilot");

-- logout a list of agents
hermes.logout({ "copilot", "opencode" })

-- logout all agents
hermes.logout()
```

> **Triggers:** [LoggedOut](#loggedout) autocommand upon completion.


### 🔑 Authenticate

Handle agent authentication.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- function signature
hermes.authenticate(auth_method_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ConnectionInitialized,
  callback = function(args)
    ---@type HermesConnectionInitialized
    local data = args.data
    local auth_method_id = table.remove(data.authMethods).id -- select auth method id somehow

    hermes.authenticate(auth_method_id)
  end,
})
```

> **Triggers:** [Authenticated](#authenticated) on success, or [TerminalAuthentication](#terminalauthentication) when the selected method is terminal.

### 🪪 Authentication Status

Query the agent's current authentication status.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

hermes.authentication_status()

vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.AuthenticationStatus,
  callback = function(args)
    ---@type HermesAuthenticationStatus
    local status = args.data
    print(status.state) -- "authenticated" | "unauthenticated" | "not_required" | "unknown"
  end,
})
```

> **Triggers:** [AuthenticationStatus](#authenticationstatus) autocommand when the status has been retrieved.

### 💬 Prompt
> **Note on `promptId`:** All agent notification autocommands (sourced from 🤖 Agent) include a `promptId` field. This UUID is generated when a prompt is sent (via `prompt()`) or when a user message chunk arrives from the agent, and it is attached to all subsequent notifications for that session so you can correlate messages within a single prompt/response cycle.


Send prompts to the agent 

There are five types of prompts you can send to an agent
 - [text](https://agentclientprotocol.com/protocol/content#text-content): Human readable prompts
 - [link](https://agentclientprotocol.com/protocol/content#resource-link): Links to resources (url, file path, etc)
 - [embedded](https://agentclientprotocol.com/protocol/content#embedded-resource): Similar to a link, but including the contents of the resource link (preferred over link if available) 
 - [image](https://agentclientprotocol.com/protocol/content#image-content): An image (encoded as a base64)
 - [audio](https://agentclientprotocol.com/protocol/content#audio-content): Audio content for communication (encoded as base64)

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local ContentType = hermes.ContentType

-- single prompt call signature
hermes.prompt(session_id, {
  type = ContentType.text,
  text = "What time is it?"
})

-- multiple prompt call signature
hermes.prompt(session_id, {
  {
    type = ContentType.text,
    text = "What time is it?"
  },
  {
    type = ContentType.link,
    name = "Example file",
    uri = "/path/to/example.txt"
  },
  { -- text
    type = ContentType.embedded,
    resource = {
      uri = "file:///home/user/script.py",
      mimeType = "text/x-python",
      text = "def hello():\n    print('Hello, world!')"
    }
  },
  { -- blob
    type = ContentType.embedded,
    resource = {
      uri = "file:///home/user/script.py",
      mimeType = "application/pdf",
      blob = "Base64-encoded binary data"
    }
  },
  {
    type = ContentType.image,
    data = "base64-encoded-image-data",
    mimeType = "image/png"
  },
  {
    type = ContentType.audio,
    data = "base64-encoded-audio-data",
    mimeType = "audio/wav"
  }
}

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionCreated,
  callback = function(args)
    ---@type HermesSessionCreated
    local data = args.data
    local sessionId = data.sessionId

    local prompt_id = hermes.prompt(sessionId, {
      type = ContentType.text,
      text = "What time is it?"
    })
  end,
})
```

> **Triggers:** [Prompted](#prompted) autocommand upon completion.

### ➕ Create Session

Create a new session. If no arguments are provided, the session defaults to either the project root or the current directory. 

```lua
local hermes = require("hermes")
local McpServerType = hermes.McpServerType
local SystemPromptMode = hermes.SystemPromptMode

-- use default session configuration
hermes.create_session()

-- customize connection configuration
hermes.create_session({
  cwd = ".", -- path to create the session in (optional)
  additional_directories = {}, -- more directories to include in addition to the root directory (relative paths are relative to cwd)
  system_prompt = { -- client-provided system instructions (requires agent capability)
    mode = SystemPromptMode.append, -- "append" (default) or "override"
    content = {
      "You are a code review specialist.",
      "Focus on security, correctness, and performance.",
    },
  },
  options = { -- initial config option values (requires agent capability)
    { id = "model", value = "claude-sonnet" },
    { id = "brave_mode", value = true },
  },
  mcp_servers = {
  { -- Http or Sse MCP server definition
    type = McpServerType.http, -- or "sse"
    name = "Human readable name for MCP server",
    url = "http://url-to-mcp-server.com",
    headers = {
      { ["Content-Type"] = "application/json" },
      { header_name = "header value" },
    },
  },
  {  -- Stdio MCP server definition
    type = McpServerType.stdio,
    name = "Human readable name for MCP server",
    command = "/path/to/the/MCP/server/executable",
    args = { "run", "--flag", "something" },
    -- Environment variables to set when launching the MCP server.
    env = {
      { name = "ENVIRONMENT_VAR_NAME", value = "value" },
    },
  },
  },
})
```

`system_prompt` can also be passed to `load_session()` and `resume_session()` (re-send it on load/resume; Hermes does not persist it). It is only sent when the connected agent advertises `sessionCapabilities.systemPrompt`.

`options` can be passed to `create_session()`, `load_session()`, and `resume_session()` to set initial config option values, e.g. `options = { { id = "model", value = "claude-sonnet" }, { id = "brave_mode", value = true } }`. It is only sent when the connected agent advertises `sessionCapabilities.options`; the agent's setup response supplies the authoritative current values.

> **Triggers:** [SessionCreated](#sessioncreated) autocommand upon completion.

### 📂 Load Session (**Optional**)

Load an existing session (replays session history)

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local McpServerType = hermes.McpServerType
local SystemPromptMode = hermes.SystemPromptMode
local session_id = "some-session-id"

-- call signature (uses defaults)
hermes.load_session(session_id)

-- call signature (with further configuration)
hermes.load_session(session_id, {
  cwd = ".", -- path to load the session from (optional, defaults to either project root or current directory)
  additional_directories = {}, -- more directories to include in addition to the root directory (relative paths are relative to cwd)
  system_prompt = { -- client-provided system instructions (requires agent capability)
    mode = SystemPromptMode.append, -- "append" (default) or "override"
    content = {
      "You are a code review specialist.",
      "Focus on security, correctness, and performance.",
    },
  },
  options = { -- initial config option values (requires agent capability)
    { id = "model", value = "claude-sonnet" },
    { id = "brave_mode", value = true },
  },
  mcp_servers = {
    { -- Http or Sse MCP server definition
      type = McpServerType.http, -- or "sse"
      name = "Human readable name for MCP server",
      url = "http://url-to-mcp-server.com",
      headers = {
        { ["Content-Type"] = "application/json" },
        { header_name = "header value" },
      },
    },
    {  -- Stdio MCP server definition
      type = McpServerType.stdio,
      name = "Human readable name for MCP server",
      command = "/path/to/the/MCP/server/executable",
      args = { "run", "--flag", "something" },
      -- Environment variables to set when launching the MCP server.
      env = {
        { name = "ENVIRONMENT_VAR_NAME", value = "value" },
      },
    },
  },
})

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionCreated,
  callback = function(args)
    ---@type HermesSessionCreated
    local data = args.data
    local session_id = data.sessionId

    hermes.load_session(session_id)
  end,
})
```

> **Triggers:** [SessionLoaded](#sessionloaded) autocommand upon completion

### ▶️ Resume Session (**Optional**)

Resume an existing session (without replaying the session history)

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local McpServerType = hermes.McpServerType
local SystemPromptMode = hermes.SystemPromptMode
local session_id = "some-session-id"

-- call signature (uses defaults)
hermes.resume_session(session_id)

-- call signature (with further configuration)
hermes.resume_session(session_id, {
  cwd = ".", -- path to load the session from (optional, defaults to either project root or current directory)
  additional_directories = {}, -- more directories to include in addition to the root directory (relative paths are relative to cwd)
  system_prompt = { -- client-provided system instructions (requires agent capability)
    mode = SystemPromptMode.append, -- "append" (default) or "override"
    content = {
      "You are a code review specialist.",
      "Focus on security, correctness, and performance.",
    },
  },
  options = { -- initial config option values (requires agent capability)
    { id = "model", value = "claude-sonnet" },
    { id = "brave_mode", value = true },
  },
  mcp_servers = {
    { -- Http or Sse MCP server definition
      type = McpServerType.http, -- or "sse"
      name = "Human readable name for MCP server",
      url = "http://url-to-mcp-server.com",
      headers = {
        { ["Content-Type"] = "application/json" },
        { header_name = "header value" },
      },
    },
    {  -- Stdio MCP server definition
      type = McpServerType.stdio,
      name = "Human readable name for MCP server",
      command = "/path/to/the/MCP/server/executable",
      args = { "run", "--flag", "something" },
      -- Environment variables to set when launching the MCP server.
      env = {
        { name = "ENVIRONMENT_VAR_NAME", value = "value" },
      },
    },
  },
})
-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionCreated,
  callback = function(args)
    ---@type HermesSessionCreated
    local data = args.data
    local session_id = data.sessionId

    hermes.resume_session(session_id)
  end,
})
```

> **Triggers:** [SessionResumed](#sessionresumed) autocommand upon completion


### 📋 List Sessions (**Optional**)

List sessions, can be filtered by project path or cursor pagination.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- list all sessions
hermes.list_sessions()

-- filter by directory
hermes.list_sessions({
  cwd = "/path/to/directory",
})

-- filter by cursor based pagination
hermes.list_sessions({
  cursor = "abc123",
})

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionsListed,
  callback = function(args)
    ---@type HermesSessionsListed
    local data = args.data
    local next_page = data.nextCursor

    -- get next page of sessions with this cursor in the current directory
    hermes.list_sessions({
      cwd = vim.fn.getcwd(),
      cursor = next_page,
    })
  end,
})
```

> **Triggers:** [SessionsListed](#sessionslisted) autocommand upon completion

### ❌ Close Session (**Optional**)

Close active session and free all resources associated with it

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local session_id = "session-id-from-create-session-response"

-- call signature
hermes.close_session(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionCreated,
  callback = function(args)
    ---@type HermesSessionCreated
    local data = args.data
    local session_id = data.sessionId

    hermes.close_session(session_id)
  end,
})
```

> **Triggers:** [SessionClosed](#sessionclosed) autocommand upon completion

### 🗑️ Delete Session (**Optional**)

Delete session from the session list

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local session_id = "session-id-from-create-session-response"

-- call signature
hermes.delete_session(session_id)

-- delete multiple sessions
hermes.delete_session({ session_id, "other-session-id" })

-- cancel session(s) before deleting them (defaults to true; set to false to disable this behavior)
hermes.delete_session(session_id, { cancel = true })

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionCreated,
  callback = function(args)
    ---@type HermesSessionCreated
    local data = args.data
    local session_id = data.sessionId

    hermes.delete_session(session_id)
  end,
})
```

> **Triggers:** [SessionDeleted](#sessiondeleted) autocommand upon completion
> [!WARNING]

### ⏹️ Cancel (**Optional**)

Cancel the current operation of the agent (e.g., stop generating text, stop a tool call in progress, etc).

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local session_id = 'session-id-from-create-session-response'

-- call signature (session ID, sub-agent session ID, or pending request ID)
hermes.cancel(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.PermissionRequest,
  callback = function(args)
    ---@type HermesPermissionRequest
    local data = args.data
    local request_id = data.requestId

    hermes.cancel(request_id)
  end,
})
```

> **Triggers:** [RequestCancelled](#requestcancelled) autocommand upon completion.

> [!NOTE]
> [RequestCancelled](#requestcancelled) may also be triggered by the agent (agents can cancel requests). A subagent session ID can also be used when supported by the connected agent.

### 🏷️ Set session title (**Optional**)

Set the title of a session.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.set_session_title(session_id, title)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionTitleUpdated,
  callback = function(args)
    ---@type HermesSessionTitleUpdated
    local data = args.data
    print("Title set to: " .. data.title)
  end,
})

hermes.set_session_title("some-session-id", "Investigate OAuth timeout")
```

> **Triggers:** [SessionTitleUpdated](#sessiontitleupdated) autocommand upon completion.

### 🎯 Set mode (**Optional**)

Set what mode the agent is in (the plan/build modes for opencode for example)

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local session_id = "some-session-id"
local mode_id = "some-mode-id"

-- call signature
hermes.set_mode(session_id, mode_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ModeUpdated,
  callback = function(args)
    ---@type HermesModeUpdated
    local data = args.data
    print("Mode changed to: " .. data.name)
  end,
})
```

> **Triggers:** [ModeUpdated](#modeupdated) autocommand upon completion.

### 🎯 Modes

Get the selectable modes for a session.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.modes(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.Modes,
  callback = function(args)
    ---@type HermesModes
    local data = args.data
    local options = data.options
    for _, option in ipairs(options) do
      print("Mode: " .. option.name .. " (value: " .. option.value .. ")")
    end
  end,
})
```

> **Triggers:** [Modes](#modes-1) autocommand with a `Selection` payload containing:
> - `options` (array): Available mode options
> - `current` (object): The currently selected mode

### 🧠 Set model (**Optional**)

Set what model the agent is using.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.set_model(sessionId, modelId)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionModelUpdated,
  callback = function(args)
    ---@type HermesSessionModelUpdated
    local data = args.data
    print("Model changed to: " .. data.name)
  end,
})
```

> **Triggers:** [SessionModelUpdated](#sessionmodelupdated) autocommand upon completion.

### 🧠 Models

Get the selectable models for a session.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local session_id = "some-session-id"

-- call signature
hermes.models(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.Models,
  callback = function(args)
    ---@type HermesModels
    local data = args.data
    local options = data.options
    for _, option in ipairs(options) do
      print("Model: " .. option.name .. " (value: " .. option.value .. ")")
    end
  end,
})
```

> **Triggers:** [Models](#models-1) autocommand with a `Selection` payload containing:
> - `options` (array): Available model options
> - `current` (object): The currently selected model

### ⚙️ Model configurations

Get the model configuration options for a session.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.model_configurations(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ModelConfigurations,
  callback = function(args)
    ---@type HermesModelConfigurations
    local configs = args.data
    for _, config in ipairs(configs) do
      print("Config: " .. config.name .. " (current: " .. config.selection.current.value .. ")")
    end
  end,
})
```

> **Triggers:** [ModelConfigurations](#modelconfigurations) autocommand with an array of model configuration options.

### ⚙️ Configure model (**Optional**)

Configure a model option for a session. Takes a table with `id` and `value` keys.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.configure_model(session_id, { id = "context_size", value = "200k" })

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ModelConfigurationUpdated,
  callback = function(args)
    print("Model configuration updated")
  end,
})
```

> **Triggers:** [ModelConfigurationUpdated](#modelconfigurationupdated) autocommand upon completion.

### 💭 Set thought_level (**Optional**)

Set the thought level for a session.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.set_thought_level(sessionId, thoughtLevelId)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ThoughtLevelUpdated,
  callback = function(args)
    ---@type HermesThoughtLevelUpdated
    local data = args.data
    print("Thought level changed to: " .. data.name)
  end,
})
```

> **Triggers:** [ThoughtLevelUpdated](#thoughtlevelupdated) autocommand upon completion.

### 💭 Thought levels

Get the selectable thought levels for a session.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.thought_levels(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ThoughtLevels,
  callback = function(args)
    ---@type HermesThoughtLevels
    local data = args.data
    local options = data.options
    for _, option in ipairs(options) do
      print("Thought Level: " .. option.name .. " (value: " .. option.value .. ")")
    end
  end,
})
```

> **Triggers:** [ThoughtLevels](#thoughtlevels) autocommand with a `Selection` payload containing:
> - `options` (array): Available thought level options
> - `current` (object): The currently selected thought level

### ⚡ Set speed (**Optional**)

Set the speed for a session. Pass `true` for a boolean fast-mode toggle (`true` = faster), or a value ID string for a speed selector (e.g. `"ultrafast"`). Hermes resolves the agent's `speed` option automatically.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.set_speed(session_id, true)
hermes.set_speed(session_id, "ultrafast")

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SpeedUpdated,
  callback = function(args)
    ---@type HermesSpeedUpdated
    local data = args.data
    print("Speed changed to: " .. tostring(data.currentValue))
  end,
})
```

> **Triggers:** [SpeedUpdated](#speedupdated) autocommand upon completion.

### ⚡ Speeds

Get the speed config options advertised by the agent (boolean fast-mode toggle and/or speed selector).

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.speeds(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.Speeds,
  callback = function(args)
    ---@type HermesSpeeds
    local options = args.data
    for _, option in ipairs(options) do
      print(option.name .. " (" .. option.type .. ") = " .. tostring(option.currentValue))
    end
  end,
})
```

> **Triggers:** [Speeds](#speeds) autocommand with an array of options for speed selection.

### ⚙️ Config options

Get all configuration options available for a session.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.config_options(session_id)

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ConfigOptions,
  callback = function(args)
    ---@type HermesConfigOptions
    local options = args.data
    for _, option in ipairs(options) do
      print(option.name .. " (" .. option.type .. ") = " .. tostring(option.currentValue))
    end
  end,
})
```

> **Triggers:** [ConfigOptions](#configoptions) autocommand with the array of all
> configuration options.

### 🔎 Session options (**Optional**)

Query the config options and mode state a session would start with, without creating or resuming it. Requires the agent capability `sessionCapabilities.options`. The optional `cwd` defaults to the project root; `additional_directories` requires `sessionCapabilities.additionalDirectories`; `session_id` requires the agent to support loading, resuming, or forking sessions.

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature (all fields optional)
hermes.session_options({
  cwd = ".",
  additional_directories = {},
  session_id = nil, -- query options for a restorable session
})

-- example
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.SessionOptions,
  callback = function(args)
    ---@type HermesSessionOptions
    local options = args.data
    if options.configOptions then
      for _, option in ipairs(options.configOptions) do
        print(option.name .. " (" .. option.type .. ") = " .. tostring(option.currentValue))
      end
    end
  end,
})
```

> **Triggers:** [SessionOptions](#sessionoptions) autocommand with the snapshot returned by the agent.

### ⚙️ Set config option (**Optional**)

Set a single configuration option by id. Takes a table with `id` and `value` keys.

`value` may be a string (for select options) or a boolean (for boolean options).

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.set_config_option(session_id, { id = "brave_mode", value = true })

-- example: toggle a boolean option whenever the agent reports new values
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ConfigOptions,
  callback = function(args)
    ---@type HermesConfigOptions
    local options = args.data
    for _, option in ipairs(options) do
      if option.id == "brave_mode" then
        hermes.set_config_option(session_id, {
          id = option.id,
          value = not option.currentValue,
        })
      end
    end
  end,
})
```

> **Triggers:** [ConfigurationUpdated](#configurationupdated) autocommand upon completion.

### ↩️ Respond

When an agent makes a request that requires user input (such as a permission request), it triggers an autocommand and pauses until the user responds. Use the `respond` method with the request ID to resume the agent's operation. If no autocommand handler is defined, a default workflow will be triggered. Requests can be disabled via the setup configuration. 

> [!WARNING]
> While Hermes is a complete ACP client, most agents available today don't fully utilize the protocol. The following autocommands are [optional features](https://agentclientprotocol.com/protocol/overview#optional-methods-2) and often handled through agent-specific tools rather than calling the ACP methods that trigger them. This means some Hermes capabilities may not be exercised depending on which agent you use.

#### 🔒 Permission request

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.respond("requestId", "optionId")

-- example: 
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.PermissionRequest,
  callback = function(args)
    ---@type HermesPermissionRequest
    local data = args.data
    local selected_option_id = table.remove(data.options).id -- select id somehow
    local request_id = data.requestId

    hermes.respond(request_id, selected_option_id)
  end,
})
```

> **Responds to:** [PermissionRequest](#permissionrequest) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for `PermissionRequest`, Hermes will use the native Neovim select menu to gather a response from the user.


#### ✏️ Write to file

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.respond("requestId")

-- example: 
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.WriteTextFile,
  callback = function(args)
    ---@type HermesWriteTextFile
    local data = args.data
    local request_id = data.requestId

    -- writing to a file doesn't take any data, but a notification is required when it is finished
    hermes.respond(request_id)
  end,
})
```

> **Responds to:** [WriteTextFile](#writetextfile) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for `WriteTextFile`, Hermes will:
> - Update buffers if they are open and mark them as modified (will not automatically save)
> - Refresh the view of any modified buffers
> - Write to the file on disk if it is not open in a buffer


#### 📖 Read from file

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- call signature
hermes.respond("requestId", "Hello World!")

-- example: 
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.ReadTextFile,
  callback = function(args)
    ---@type HermesReadTextFile
    local data = args.data
    local requestId = data.requestId
    local filename = data.path
    local _start = data.line -- optional, may not be provided by the agent
    local _end = data.limit -- optional, may not be provided by the agent 
    local file = io.open(filename, "r")
    local content = file:read("*all")
    file:close()

    hermes.respond(requestId, content)
  end,
})
```

> **Responds to:** [ReadTextFile](#readtextfile) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for `ReadTextFile`, Hermes will:
> - Read the file from disk if one is not open in a buffer
> - Read the current state of the open buffer if the target file is open
> - Start at the `line` number if defined
> - End at the `limit` number if defined

#### 🔑 Authentication via terminal

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

-- simple boolean response, true if successful, false if authentication failed
local successfully_authenticated = true;

-- call signature
hermes.respond("requestId", successfully_authenticated);

vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.TerminalAuthentication,
  callback = function(event)
    ---@type HermesTerminalAuthentication
    local data = event.data
    local request_id = data.requestId

    -- set up commands
    local cmd = vim.list_extend({ data.command }, data.args or {})
    local env = vim.tbl_extend("force", vim.fn.environ(), data.env or {})

    -- trigger authentication flow
    vim.api.nvim_command("botright new")
    vim.fn.termopen(cmd, {
      env = env,
      on_exit = function(_, exit_code)
        hermes.respond(request_id, exit_code == 0)
      end,
    })
  end,
})
```

> **Responds to:** [TerminalAuthentication](#terminalauthentication) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for `TerminalAuthentication`, Hermes will:
> - Report terminal authentication as unsupported (no default can be applied)

#### 💻 Create Terminal for agent communication 

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local terminals = {}

-- call signature
hermes.respond("requestId", "terminalId")

-- example:     
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.TerminalCreate,
  callback = function(event)
    ---@type HermesTerminalCreate
    local data = event.data
    local terminal_id = "your-generated-terminal-id" -- generate a unique id for terminal
    local request_id = data.requestId
    local command = data.command
    local term_args = data.args or {}
    local byte_limit = data.outputByteLimit

    -- lua combines args and command (add command to the beginning of args)
    table.insert(term_args, 1, command)

    terminals[terminal_id] = vim.fn.jobstart(term_args, {
      env = data.env,
      cwd = data.cwd,
    })

    hermes.respond(request_id, terminal_id);
  end,
})
```

> **Responds to:** [TerminalCreate](#terminalcreate) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for `TerminalCreate`, Hermes will:
> - Create a terminal attached to a buffer (hidden by default)
> - Handle byte limit constraints if defined

> [!WARNING]
> If no `TerminalCreate` autocommand is registered, Hermes will use default functionality to manage **all** subsequent terminal interaction.

#### 📤 Provide terminal output to the assistant 

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local terminals = {}
local is_truncated = true;

-- call signature (truncated defaults to false)
hermes.respond("requestId", "terminal output text")

-- call signature with truncation defined
hermes.respond("requestId", {
  output = "terminal output text",
  truncated = is_truncated,
})

-- example:
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.TerminalOutput,
  callback = function(args)
    ---@type HermesTerminalOutput
    local data = args.data
    local requestId = data.requestId
    local terminalId = data.terminalId
    local terminalOutput = terminals[terminalId].output -- get output somehow

    hermes.respond(requestId, terminalOutput);
  end,
})
```

> **Responds to:** [TerminalOutput](#terminaloutput) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for [TerminalCreate](#terminalcreate), Hermes will:
> - Collect and send the terminal output to the agent

#### 🚪 Reporting terminal exit

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local terminals = {}

-- call signature for termination signal
hermes.respond("requestId", "SIGTERM")


-- call signature for exit code
hermes.respond("requestId", 0)

-- call signature with exit code and termination signal
hermes.respond("requestId", {
  exitCode = 9,
  signal = "SIGKILL"
})

-- example:
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.TerminalExit,
  callback = function(args)
    ---@type HermesTerminalExit
    local data = args.data
    local requestId = data.requestId
    local terminalId = data.terminalId

    hermes.respond(requestId, {
      exitCode = terminals[terminalId].exitCode, -- get output somehow
      signal = terminals[terminalId].signal, -- get output somehow
    });
  end,
})
```

> **Responds to:** [TerminalExit](#terminalexit) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for [TerminalCreate](#terminalcreate), Hermes will:
> - Wait for and report terminal exit details

#### ⚡ Kill terminal process

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local terminals = {}

-- call signature with exit code and termination signal
hermes.respond("requestId")

-- example:
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.TerminalKill,
  callback = function(args)
    ---@type HermesTerminalKill
    local data = args.data
    local request_id = data.requestId

    hermes.respond(request_id);
  end,
})
```

> **Responds to:** [TerminalKill](#terminalkill) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for [TerminalCreate](#terminalcreate), Hermes will:
> - Stop the process running in the terminal

#### 🔓 Release terminal process

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local terminals = {}

-- call signature with exit code and termination signal
hermes.respond("requestId")

-- example:
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.TerminalRelease,
  callback = function(args)
    ---@type HermesTerminalRelease
    local data = args.data
    local request_id = data.requestId

    hermes.respond(request_id);
  end,
})
```

> **Responds to:** [TerminalRelease](#terminalrelease) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for [TerminalCreate](#terminalcreate), Hermes will:
> - Stop any process running in the terminal
> - Remove the terminal
> - Delete the attached buffer (can be configured to omit this step)

#### 📋 User/Form input (elicitation)

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local ElicitationAction = hermes.ElicitationAction


-- Accept and provide content for the requested fields:
hermes.respond("requestId", {
  action = ElicitationAction.accept,
  content = { name = "Alice", age = 30 },
})

-- Decline without providing content:
hermes.respond("requestId", { action = ElicitationAction.decline })

-- Cancel the elicitation entirely:
hermes.respond("requestId", { action = ElicitationAction.cancel })

-- example:
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.FormElicitation,
  callback = function(args)
    ---@type HermesFormElicitation
    local data = args.data
    local requestId = data.requestId
    local mode = data.mode -- "form"
    local message = data.message -- the prompt shown to the user

    hermes.respond(requestId, {
      action = ElicitationAction.accept,
      content = { name = vim.fn.input(message .. ": ") },
    })
  end,
})
```

> **Responds to:** [FormElicitation](#formelicitation) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for [FormElicitation](#formelicitation), Hermes will:
> - Report that form elicitation is not a supported capability
> - Cancel any elicitation requests it may receive (should not happen when capabilities are reported as unsupported)

#### 🔗 Browser input (elicitation)

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand
local ElicitationAction = hermes.ElicitationAction

-- Decline without providing content:
hermes.respond("requestId", { action = ElicitationAction.decline })

-- Cancel the elicitation entirely:
hermes.respond("requestId", { action = ElicitationAction.cancel })

-- example:
vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.UrlElicitation,
  callback = function(args)
    ---@type HermesUrlElicitation
    local data = args.data
    local requestId = data.requestId

    hermes.respond(requestId, { action = ElicitationAction.decline })
  end,
})
```

> **Responds to:** [UrlElicitation](#urlelicitation) autocommand.
>
> **Default behavior:** If no autocommand handler is defined for [UrlElicitation](#urlelicitation), Hermes will:
> - Report that url elicitation is not a supported capability
> - Cancel any elicitation requests it may receive (should not happen when capabilities are reported as unsupported)

## 📡 Autocommands

Hermes generates autocommands for all communication between agent and client. Here's an example of hooking into one:

```lua
local hermes = require("hermes")
local Autocommand = hermes.Autocommand

vim.api.nvim_create_autocmd("User", {
  group = "hermes",
  pattern = Autocommand.AgentTextMessage,
  callback = function(args)
    ---@type HermesAgentTextMessage
    local data = args.data
    print("Received some text from our assistant: " .. data.update.content.text)
  end,
})
```

Below is a list of all autocommands and their associated data (passed to the callback in the `args.data` field). Hermes will only trigger autocommands if there is a listener defined for it (I.E. You have created one like the example above)

> [!TIP]
> Every autocommand's payload has a corresponding LuaLS class named after the autocommand (e.g. `AgentTextMessage` delivers a `HermesAgentTextMessage` payload, `PermissionRequest` delivers a `HermesPermissionRequest`, `ConfigOptions` delivers a `HermesConfigOptions` array). Cast `args.data` inside your callback — as in the example above — to get completion and type checking for the payload fields.

<table>
  <thead>
    <tr>
      <th>Autocommand</th>
      <th>Description</th>
      <th>Source</th>
      <th>Schema</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>AgentImageMessage</code></td>
      <td>An image from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_message_chunk",
    "content": {
      "type": "image",
      "data": "base64 string",
      "mimeType": "string",
      "uri": "string (optional)",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AgentImageThought</code></td>
      <td>Visual reasoning/thought from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_thought_chunk",
    "content": {
      "type": "image",
      "data": "base64 string",
      "mimeType": "string",
      "uri": "string (optional)",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr id="agentslist">
      <td><code>AgentList</code></td>
      <td>List of available agents</td>
      <td>⚡ <a href="#-agents">agents()</a></td>
      <td><pre><code class="language-json">{
  "agents": [
    {
      "id": "string",
      "name": "string",
      "version": "string",
      "license": "string",
      "description": "string",
      "website": "url string",
      "repository": "url string",
      "icon": "url string",
      "icon_pixel_data": { "width": 16, "height": 16, "pixels": [0] },
      "distributions": ["binary", "npx", "uvx"]
    }
  ]
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AgentResourceLinkMessage</code></td>
      <td>A resource link from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_message_chunk",
    "content": {
      "type": "resource_link",
      "name": "string",
      "uri": "string",
      "description": "string (optional)",
      "mimeType": "string (optional)",
      "size": "number (optional)",
      "title": "string (optional)",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AgentResourceLinkThought</code></td>
      <td>Resource link thought from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_thought_chunk",
    "content": {
      "type": "resource_link",
      "name": "string",
      "uri": "string",
      "description": "string (optional)",
      "mimeType": "string (optional)",
      "size": "number (optional)",
      "title": "string (optional)",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AgentResourceMessage</code></td>
      <td>A resource from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_message_chunk",
    "content": {
      "type": "resource",
      "resource": {
        "text": "string (if text resource)",
        "blob": "string (if blob resource)",
        "uri": "string",
        "mimeType": "string (optional)"
      },
      "annotations": { "audience": [], "lastModified": "string" }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AgentResourceThought</code></td>
      <td>Resource-based thought from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_thought_chunk",
    "content": {
      "type": "resource",
      "resource": {
        "text": "string (if text resource)",
        "blob": "string (if blob resource)",
        "uri": "string",
        "mimeType": "string (optional)"
      },
      "annotations": { "audience": [], "lastModified": "string" }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AgentTextMessage</code></td>
      <td>A text message from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_message_chunk",
    "content": {
      "type": "text",
      "text": "string",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AgentTextThought</code></td>
      <td>Textual thought/reasoning from the agent</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "agent_thought_chunk",
    "content": {
      "type": "text",
      "text": "string",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr id="authenticated">
      <td><code>Authenticated</code></td>
      <td>Authentication completed</td>
      <td>⚡ <a href="#-authenticate">authenticate()</a></td>
      <td><pre><code class="language-json">{
}</code></pre></td>
    </tr>
    <tr id="authenticationstatus">
      <td><code>AuthenticationStatus</code></td>
      <td>Current authentication status snapshot</td>
      <td>⚡ <a href="#-authentication-status">authentication_status()</a></td>
      <td><pre><code class="language-json">{
  "state": "authenticated | unauthenticated | not_required | unknown",
  "accounts": [
    {
      "label": "string",
      "active": true,
      "email": "string (optional)",
      "name": "string (optional)",
      "organization": "string (optional)",
      "description": "string (optional)"
    }
  ]
}</code></pre></td>
    </tr>
    <tr id="authenticationstatusupdate">
      <td><code>AuthenticationStatusUpdate</code></td>
      <td>Authentication status changed (full snapshot)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "state": "authenticated | unauthenticated | not_required | unknown",
  "accounts": [
    {
      "label": "string",
      "active": true
    }
  ]
}</code></pre></td>
    </tr>
    <tr>
      <td><code>AvailableCommands</code></td>
      <td>Available commands are updated</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "available_commands_update",
    "availableCommands": [
      {
        "id": "string",
        "name": "string",
        "description": "string (optional)"
      }
    ]
  }
}</code></pre></td>
    </tr>
    <tr id="compactionsummarychunk">
      <td><code>CompactionSummaryChunk</code></td>
      <td>Streamed chunk of a compaction summary</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "compaction_summary_chunk",
    "compactionId": "string",
    "content": {
      "type": "text",
      "text": "string"
    }
  }
}</code></pre></td>
    </tr>
    <tr id="compactionupdate">
      <td><code>CompactionUpdate</code></td>
      <td>Status update for a context compaction</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "compaction_update",
    "compactionId": "string",
    "status": "in_progress",
    "summary": [
      { "type": "text", "text": "string" }
    ],
    "error": "string (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="configoptions">
      <td><code>ConfigOptions</code></td>
      <td>All configuration options for a session</td>
      <td>⚡ <a href="#-config-options">config_options()</a></td>
      <td><pre><code class="language-json">[
  {
    "id": "string",
    "name": "string",
    "description": "string (optional)",
    "category": "string (optional)",
    "type": "boolean",
    "currentValue": true
  }
]</code></pre></td>
    </tr>
    <tr id="configurationoption">
      <td><code>ConfigurationOption</code></td>
      <td>Configuration option updates</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "config_option_update",
    "configOptions": [
      {
        "id": "string",
        "name": "string",
        "description": "string (optional)",
        "category": "string (optional)",
        "type": "select",
        "currentValue": "string",
        "options": [
          { "value": "string", "name": "string", "description": "string (optional)" }
        ]
      }
    ]
  }
}</code></pre></td>
    </tr>
    <tr id="configurationupdated">
      <td><code>ConfigurationUpdated</code></td>
      <td>Session configuration updated</td>
      <td>⚡ <a href="#-set-config-option-optional">set_config_option()</a> / <a href="#-configure-model-optional">configure_model()</a></td>
      <td><pre><code class="language-json">{
  "configOptions": [
    {
      "id": "string",
      "name": "string",
      "description": "string (optional)",
      "category": "string (optional)",
      "type": "select",
      "currentValue": "string",
      "options": [
        { "value": "string", "name": "string", "description": "string (optional)" },
        {
          "group": "string",
          "name": "string",
          "options": [
            { "value": "string", "name": "string", "description": "string (optional)" }
          ]
        }
      ]
    }
  ]
}</code></pre></td>
    </tr>
    <tr id="connectioninitialized">
      <td><code>ConnectionInitialized</code></td>
      <td>Connection established with agent</td>
      <td>⚡ <a href="#-connect">connect()</a></td>
      <td><pre><code class="language-json">{
  "protocolVersion": "string",
  "agentCapabilities": {
    "loadSession": "boolean",
    "promptCapabilities": {
      "image": "boolean",
      "audio": "boolean",
      "embeddedContext": "boolean"
    },
    "mcpCapabilities": {
      "http": "boolean",
      "sse": "boolean",
      "acp": "boolean"
    },
    "sessionCapabilities": {
      "list": "boolean",
      "fork": "boolean",
      "resume": "boolean",
      "close": "boolean",
      "additionalDirectories": "boolean",
      "delete": "boolean",
      "title": "boolean",
      "options": "boolean"
    },
    "auth": {
      "logout": "boolean"
    }
  },
  "authMethods": [
    {
      "id": "string",
      "name": "string",
      "description": "string (optional)"
    }
  ],
  "agentInfo": {
    "name": "string",
    "version": "string",
    "title": "string (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="elicitationcomplete">
      <td><code>ElicitationComplete</code></td>
      <td>Agent notifies that an elicitation has completed</td>
      <td>🤖 Agent (notification)</td>
      <td><pre><code class="language-json">{
  "elicitationId": "uuid string"
}</code></pre></td>
    </tr>
    <tr id="formelicitation">
      <td><code>FormElicitation</code></td>
      <td>Agent requests form-based elicitation (structured user input)</td>
      <td>🤖 Agent (requires -> <a href="#-responding-to-form-elicitation">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "mode": "form",
  "scope": { ... },
  "schema": { ... },
  "message": "string"
}</code></pre></td>
    </tr>
    <tr id="loggedout">
      <td><code>LoggedOut</code></td>
      <td>Agent logout completed</td>
      <td>⚡ <a href="#-logout">logout()</a></td>
      <td><pre><code class="language-json">{}</code></pre></td>
    </tr>
    <tr id="modecurrent">
      <td><code>ModeCurrent</code></td>
      <td>Current mode changes</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "current_mode_update",
    "currentModeId": "string"
  }
}</code></pre></td>
    </tr>
    <tr id="modelconfigurations">
      <td><code>ModelConfigurations</code></td>
      <td>Available model configuration options retrieved</td>
      <td>⚡ <a href="#-model-configurations">model_configurations()</a></td>
      <td><pre><code class="language-json">[{
  "id": "string",
  "name": "string",
  "description": "string (optional)",
  "selection": {
    "options": [
      {
        "value": "string",
        "name": "string",
        "description": "string (optional)",
        "group": "string (optional)"
      }
    ],
    "current": {
      "value": "string",
      "name": "string",
      "description": "string (optional)",
      "group": "string (optional)"
    }
  }
}]</code></pre></td>
    </tr>
    <tr id="modelconfigurationupdated">
      <td><code>ModelConfigurationUpdated</code></td>
      <td>Model configuration options updated</td>
      <td>⚡ <a href="#-configure-model-optional">configure_model()</a></td>
      <td><pre><code class="language-json">[{
  "id": "string",
  "name": "string",
  "description": "string (optional)",
  "selection": {
    "options": [
      {
        "value": "string",
        "name": "string",
        "description": "string (optional)",
        "group": "string (optional)"
      }
    ],
    "current": {
      "value": "string",
      "name": "string",
      "description": "string (optional)",
      "group": "string (optional)"
    }
  }
}]</code></pre></td>
    </tr>
    <tr id="models-1">
      <td><code>Models</code></td>
      <td>Available models retrieved</td>
      <td>⚡ <a href="#-models">models()</a></td>
      <td><pre><code class="language-json">{
  "options": [
    {
      "value": "string",
      "name": "string",
      "description": "string (optional)",
      "group": "string (optional)"
    }
  ],
  "current": {
    "value": "string",
    "name": "string",
    "description": "string (optional)",
    "group": "string (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="modes-1">
      <td><code>Modes</code></td>
      <td>Available modes retrieved</td>
      <td>⚡ <a href="#-modes">modes()</a></td>
      <td><pre><code class="language-json">{
  "options": [
    {
      "value": "string",
      "name": "string",
      "description": "string (optional)",
      "group": "string (optional)"
    }
  ],
  "current": {
    "value": "string",
    "name": "string",
    "description": "string (optional)",
    "group": "string (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="modeupdated">
      <td><code>ModeUpdated</code></td>
      <td>Session mode changed</td>
      <td>⚡ <a href="#-set-mode-optional">set_mode()</a></td>
      <td><pre><code class="language-json">{
  "value": "string",
  "name": "string",
  "description": "string (optional)",
  "group": "string (optional)"
}</code></pre></td>
    </tr>
    <tr id="notice">
      <td><code>Notice</code></td>
      <td>Informational notice for the user</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "notice",
    "severity": "info",
    "title": "string",
    "description": "string (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="permissionrequest">
      <td><code>PermissionRequest</code></td>
      <td>Agent requests permission to execute a tool</td>
      <td>🤖 Agent (requires -> <a href="#-permission-request">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "toolCall": {
    "toolCallId": "string",
    "kind": "Read | Edit | Delete | Move | Search | Execute | Think | Fetch | SwitchMode | Other (optional)",
    "status": "Pending | InProgress | Completed | Cancelled | Error (optional)",
    "title": "string (optional)",
    "name": "string (optional)",
    "content": [
      {
        "type": "content",
        "content": {
          "type": "text",
          "text": "I need to read src/main.rs"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "image",
          "data": "iVBORw0KGgo...",
          "mimeType": "image/png"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "audio",
          "data": "UklGRiT0...",
          "mimeType": "audio/wav"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "resource",
          "resource": {
            "text": "def hello():\n    print('hello')",
            "uri": "file:///home/user/script.py",
            "mimeType": "text/x-python"
          }
        }
      },
      {
        "type": "content",
        "content": {
          "type": "resource_link",
          "name": "Documentation",
          "uri": "file:///docs/api.md"
        }
      },
      {
        "type": "diff",
        "path": "src/main.rs",
        "oldText": "let x = 1;",
        "newText": "let x = 2;"
      },
      {
        "type": "terminal",
        "terminalId": "term-abc123"
      }
    ],
    "locations": [{ "path": "string", "line": "number (optional)" }],
    "rawInput": "JSON value (optional)",
    "rawOutput": "JSON value (optional)"
  },
  "options": [{ "id": "string", "label": "string", "description": "string (optional)" }]
}</code></pre></td>
    </tr>
    <tr>
      <td><code>Plan</code></td>
      <td>Agent generates a plan (<code>plan</code> session update)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "plan",
    "entries": [
      { "content": "string", "priority": "High | Medium | Low", "status": "Pending | InProgress | Completed | Cancelled" }
    ]
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>PlanRemoved</code></td>
      <td>Agent removes/dismisses a plan</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "plan_removed",
    "planId": "string"
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>PlanUpdate</code></td>
      <td>Agent creates or replaces a plan (ACP plan operations; supports multiple plans via <code>planId</code>)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "plan_update",
    "plan": {
      "type": "items | markdown",
      "planId": "string",
      "entries": [{ "content": "string", "priority": "high | medium | low", "status": "pending | in_progress | completed" }],
      "content": "string (markdown plans)",
      "path": "/absolute/path/to/plan.md (optional, markdown plans)"
    }
  }
}</code></pre></td>
    </tr>
    <tr id="progress">
      <td><code>Progress</code></td>
      <td>Download progress update (binary, registry, agent)</td>
      <td>⚡ <a href="#-commands">:Hermes install</a>, <a href="#-commands">:Hermes update</a>, <a href="#-agents">agents()</a>, <a href="#-connect">connect()</a>, <a href="#-setup">setup()</a></td>
      <td><pre><code class="language-json">{
  "id": "string",
  "title": "string",
  "source": "string",
  "status": "running | success | failure",
  "percent": "number (optional)",
  "text": ["string (optional)"]
}</code></pre></td>
    </tr>
    <tr id="prompted">
      <td><code>Prompted</code></td>
      <td>Agent response received</td>
      <td>⚡ <a href="#-prompt">prompt()</a></td>
      <td><pre><code class="language-json">{
  "stopReason": "string (e.g., 'Stop', 'Cancelled', 'Error')"
}</code></pre></td>
    </tr>
    <tr id="readtextfile">
      <td><code>ReadTextFile</code></td>
      <td>Agent requests to read a text file</td>
      <td>🤖 Agent (requires -> <a href="#-read-from-file">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "path": "string",
  "line": "number (optional, 1-based)",
  "limit": "number (optional, max lines to read)"
}</code></pre></td>
    </tr>
    <tr id="requestcancelled">
      <td><code>RequestCancelled</code></td>
      <td>Cancelled a pending request (Can be triggered by the user or the agent)</td>
      <td>🤖 Agent (notification), ⚡ <a href="#-cancel">cancel()</a></td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string"
}</code></pre></td>
    </tr>
    <tr id="sessionclosed">
      <td><code>SessionClosed</code></td>
      <td>Active session closed</td>
      <td>⚡ <a href="#-close-session-optional">close_session()</a></td>
      <td><pre><code class="language-json">{
  "sessionId": "string"
}</code></pre></td>
    </tr>
    <tr id="sessioncreated">
      <td><code>SessionCreated</code></td>
      <td>New session created</td>
      <td>⚡ <a href="#-create-session">create_session()</a></td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "modes": {
    "currentModeId": "string",
    "availableModes": [
      {
        "id": "string",
        "name": "string",
        "description": "string (optional)"
      }
    ]
  },
  "configOptions": [
    {
      "id": "string",
      "name": "string",
      "description": "string (optional)",
      "category": "string (optional)",
      "type": "select",
      "currentValue": "string",
      "options": [
        { "value": "string", "name": "string", "description": "string (optional)" },
        {
          "group": "string",
          "name": "string",
          "options": [
            { "value": "string", "name": "string", "description": "string (optional)" }
          ]
        }
      ]
    }
  ]
}</code></pre></td>
    </tr>
    <tr id="sessiondeleted">
      <td><code>SessionDeleted</code></td>
      <td>Session deleted</td>
      <td>⚡ <a href="#-delete-session-optional">delete_session()</a></td>
      <td><pre><code class="language-json">{
  "sessionId": "string"
}</code></pre></td>
    </tr>
    <tr id="sessionforked">
      <td><code>SessionForked</code></td>
      <td>Session forked successfully</td>
      <td>⚡ <a href="#-load-session-optional">fork_session()</a></td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "modes": {
    "currentModeId": "string",
    "availableModes": [
      {
        "id": "string",
        "name": "string",
        "description": "string (optional)"
      }
    ]
  },
  "configOptions": [
    {
      "id": "string",
      "name": "string",
      "description": "string (optional)",
      "category": "string (optional)",
      "type": "select",
      "currentValue": "string",
      "options": [
        { "value": "string", "name": "string", "description": "string (optional)" },
        {
          "group": "string",
          "name": "string",
          "options": [
            { "value": "string", "name": "string", "description": "string (optional)" }
          ]
        }
      ]
    }
  ]
}</code></pre></td>
    </tr>
    <tr id="sessionloaded">
      <td><code>SessionLoaded</code></td>
      <td>Session loaded successfully</td>
      <td>⚡ <a href="#-load-session-optional">load_session()</a></td>
      <td><pre><code class="language-json">{
  "modes": {
    "currentModeId": "string",
    "availableModes": [
      {
        "id": "string",
        "name": "string",
        "description": "string (optional)"
      }
    ]
  },
  "configOptions": [
    {
      "id": "string",
      "name": "string",
      "description": "string (optional)",
      "category": "string (optional)",
      "type": "select",
      "currentValue": "string",
      "options": [
        { "value": "string", "name": "string", "description": "string (optional)" },
        {
          "group": "string",
          "name": "string",
          "options": [
            { "value": "string", "name": "string", "description": "string (optional)" }
          ]
        }
      ]
    }
  ]
}</code></pre></td>
    </tr>
    <tr id="sessionmessage">
      <td><code>SessionMessage</code></td>
      <td>A complete message upsert within a session transcript (subagent sessions)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "session_message",
    "messageId": "string",
    "senderSessionId": "string (optional)",
    "recipientSessionId": "string (optional)",
    "senderMessageId": "string (optional)",
    "recipientMessageId": "string (optional)",
    "content": [
      {
        "type": "text | image | audio | resource | resource_link",
        "text": "string (text)",
        ...
      }
    ],
    "_meta": "object (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="sessionmessagechunk">
      <td><code>SessionMessageChunk</code></td>
      <td>A streamed content block appended to a message (subagent sessions)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "session_message_chunk",
    "messageId": "string",
    "content": {
      "type": "text | image | audio | resource | resource_link",
      "text": "string (text)",
      ...
    }
  }
}</code></pre></td>
    </tr>
    <tr id="sessionmodelupdated">
      <td><code>SessionModelUpdated</code></td>
      <td>Session model updated</td>
      <td>⚡ <a href="#-set-model-optional">set_model()</a></td>
      <td><pre><code class="language-json">{
  "value": "string",
  "name": "string",
  "description": "string (optional)",
  "group": "string (optional)"
}</code></pre></td>
    </tr>
    <tr id="sessionoptions">
      <td><code>SessionOptions</code></td>
      <td>Config options and modes a session would start with</td>
      <td>⚡ <a href="#-session-options-optional">session_options()</a></td>
      <td><pre><code class="language-json">{
  "configOptions": [ ... ], // optional
  "modes": {                // optional
    "currentModeId": "string",
    "availableModes": [ ... ]
  }
}</code></pre></td>
    </tr>
    <tr id="sessionresumed">
      <td><code>SessionResumed</code></td>
      <td>Session resumed successfully</td>
      <td>⚡ <a href="#-load-session-optional">resume_session()</a></td>
      <td><pre><code class="language-json">{
  "modes": {
    "currentModeId": "string",
    "availableModes": [
      {
        "id": "string",
        "name": "string",
        "description": "string (optional)"
      }
    ]
  },
  "configOptions": [
    {
      "id": "string",
      "name": "string",
      "description": "string (optional)",
      "category": "string (optional)",
      "type": "select",
      "currentValue": "string",
      "options": [
        { "value": "string", "name": "string", "description": "string (optional)" },
        {
          "group": "string",
          "name": "string",
          "options": [
            { "value": "string", "name": "string", "description": "string (optional)" }
          ]
        }
      ]
    }
  ]
}</code></pre></td>
    </tr>
    <tr id="sessionslisted">
      <td><code>SessionsListed</code></td>
      <td>Session list received</td>
      <td>⚡ <a href="#-load-session-optional">list_sessions()</a></td>
      <td><pre><code class="language-json">{
  "sessions": [
    {
      "sessionId": "string",
      "cwd": "string",
      "additionalDirectories": ["string"],
      "title": "string (optional)",
      "updatedAt": "string (optional)"
    }
  ],
  "nextCursor": "string (optional)"
}</code></pre></td>
    </tr>
    <tr id="sessiontitleupdated">
      <td><code>SessionTitleUpdated</code></td>
      <td>Session title set (persisted title returned by agent)</td>
      <td>⚡ <a href="#-set-session-title-optional">set_session_title()</a></td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "title": "string"
}</code></pre></td>
    </tr>
    <tr id="sessionupdate">
      <td><code>SessionUpdate</code></td>
      <td>Session metadata updated (title, timestamps, etc.)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "session_info_update",
    "title": "string (optional)",
    "updatedAt": "string (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="subagentupdate">
      <td><code>SubAgentUpdate</code></td>
      <td>Agent announces or updates an owned child session (subagent sessions)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "subagent_update",
    "sessionId": "string (child session ID)",
    "title": "string (optional, omitted = unchanged, null = cleared)",
    "description": "string (optional, omitted = unchanged, null = cleared)",
    "capabilities": {
      "cancel": {}
    },
    "state": {
      "state": "running | requires_action | idle | unknown",
      "stopReason": "string (optional)",
      "error": { "code": "number", "message": "string" }
    },
    "cwd": "string (optional)",
    "additionalDirectories": ["string (optional)"],
    "_meta": "object (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="terminalauthentication">
      <td><code>TerminalAuthentication</code></td>
      <td>Terminal auth method selected, run it in a terminal</td>
      <td>⚡ <a href="#-authenticate">authenticate()</a></td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "id": "string",
  "name": "string",
  "description": "string (optional)",
  "args": ["string"],
  "env": {"key": "value"},
  "command": "string"
}</code></pre></td>
    </tr>
    <tr id="terminalcreate">
      <td><code>TerminalCreate</code></td>
      <td>Agent requests to create a terminal for command execution</td>
      <td>🤖 Agent (requires -> <a href="#-create-terminal-for-agent-communication">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "command": "string",
  "args": ["string"],
  "env": [{"name": "string", "value": "string"}],
  "cwd": "string (optional)",
  "outputByteLimit": "number (optional)"
}</code></pre></td>
    </tr>
    <tr id="terminalexit">
      <td><code>TerminalExit</code></td>
      <td>Agent requests notification when terminal process exits</td>
      <td>🤖 Agent (requires -> <a href="#-reporting-terminal-exit">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "terminalId": "string"
}</code></pre></td>
    </tr>
    <tr id="terminalkill">
      <td><code>TerminalKill</code></td>
      <td>Agent requests to kill a terminal process</td>
      <td>🤖 Agent (requires -> <a href="#-kill-terminal-process">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "terminalId": "string",
  "signal": "string (optional, e.g., 'SIGTERM', 'SIGKILL')"
}</code></pre></td>
    </tr>
    <tr id="terminaloutput">
      <td><code>TerminalOutput</code></td>
      <td>Agent requests terminal output</td>
      <td>🤖 Agent (requires -> <a href="#-provide-terminal-output-to-the-assistant">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "terminalId": "string",
  "byteLimit": "number (optional)"
}</code></pre></td>
    </tr>
    <tr id="terminalrelease">
      <td><code>TerminalRelease</code></td>
      <td>Agent requests to release a terminal</td>
      <td>🤖 Agent (requires -> <a href="#-release-terminal-process">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "terminalId": "string"
}</code></pre></td>
    </tr>
    <tr id="thoughtlevels">
      <td><code>ThoughtLevels</code></td>
      <td>Available thought levels retrieved</td>
      <td>⚡ <a href="#-thought-levels">thought_levels()</a></td>
      <td><pre><code class="language-json">{
  "options": [
    {
      "value": "string",
      "name": "string",
      "description": "string (optional)",
      "group": "string (optional)"
    }
  ],
  "current": {
    "value": "string",
    "name": "string",
    "description": "string (optional)",
    "group": "string (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="thoughtlevelupdated">
      <td><code>ThoughtLevelUpdated</code></td>
      <td>Session thought level updated</td>
      <td>⚡ <a href="#-set-thought-level-optional">set_thought_level()</a></td>
      <td><pre><code class="language-json">{
  "value": "string",
  "name": "string",
  "description": "string (optional)",
  "group": "string (optional)"
}</code></pre></td>
    </tr>
    <tr id="speeds">
      <td><code>Speeds</code></td>
      <td>Available speed config options retrieved</td>
      <td>⚡ <a href="#-speeds">speeds()</a></td>
      <td><pre><code class="language-json">[
  {
    "id": "string",
    "name": "string",
    "description": "string (optional)",
    "category": "speed",
    "type": "boolean",
    "currentValue": true
  },
  {
    "id": "string",
    "name": "string",
    "description": "string (optional)",
    "category": "speed",
    "type": "select",
    "currentValue": "string",
    "options": [
      { "value": "string", "name": "string", "description": "string (optional)" }
    ]
  }
]</code></pre></td>
    </tr>
    <tr id="speedupdated">
      <td><code>SpeedUpdated</code></td>
      <td>Session speed updated</td>
      <td>⚡ <a href="#-set-speed-optional">set_speed()</a></td>
      <td><pre><code class="language-json">{
  "id": "string",
  "name": "string",
  "description": "string (optional)",
  "category": "speed",
  "type": "boolean | select",
  "currentValue": true | "string",
  "options": [
    { "value": "string", "name": "string", "description": "string (optional)" }
  ]
}</code></pre></td>
    </tr>
    <tr>
      <td><code>ToolCall</code></td>
      <td>Agent makes a tool call</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "tool_call",
    "toolCallId": "string",
    "title": "string",
    "name": "string (optional)",
    "kind": "Read | Edit | Delete | Move | Search | Execute | Think | Fetch | SwitchMode | Other",
    "status": "Pending | InProgress | Completed | Cancelled | Error",
    "content": [
      {
        "type": "content",
        "content": {
          "type": "text",
          "text": "I need to read src/main.rs"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "image",
          "data": "iVBORw0KGgo...",
          "mimeType": "image/png"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "audio",
          "data": "UklGRiT0...",
          "mimeType": "audio/wav"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "resource",
          "resource": {
            "text": "def hello():\n    print('hello')",
            "uri": "file:///home/user/script.py",
            "mimeType": "text/x-python"
          }
        }
      },
      {
        "type": "content",
        "content": {
          "type": "resource_link",
          "name": "Documentation",
          "uri": "file:///docs/api.md"
        }
      },
      {
        "type": "diff",
        "path": "src/main.rs",
        "oldText": "let x = 1;",
        "newText": "let x = 2;"
      },
      {
        "type": "terminal",
        "terminalId": "term-abc123"
      }
    ],
    "locations": [
      {
        "path": "string",
        "line": "number (optional)"
      }
    ],
    "rawInput": "JSON value (optional)",
    "rawOutput": "JSON value (optional)"
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>ToolCallUpdate</code></td>
      <td>Tool call is updated (e.g., progress, output)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "tool_call_update",
    "toolCallId": "string",
    "kind": "Read | Edit | Delete | Move | Search | Execute | Think | Fetch | SwitchMode | Other (optional)",
    "status": "Pending | InProgress | Completed | Cancelled | Error (optional)",
    "title": "string (optional)",
    "name": "string (optional)",
    "content": [
      {
        "type": "content",
        "content": {
          "type": "text",
          "text": "I need to read src/main.rs"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "image",
          "data": "iVBORw0KGgo...",
          "mimeType": "image/png"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "audio",
          "data": "UklGRiT0...",
          "mimeType": "audio/wav"
        }
      },
      {
        "type": "content",
        "content": {
          "type": "resource",
          "resource": {
            "text": "def hello():\n    print('hello')",
            "uri": "file:///home/user/script.py",
            "mimeType": "text/x-python"
          }
        }
      },
      {
        "type": "content",
        "content": {
          "type": "resource_link",
          "name": "Documentation",
          "uri": "file:///docs/api.md"
        }
      },
      {
        "type": "diff",
        "path": "src/main.rs",
        "oldText": "let x = 1;",
        "newText": "let x = 2;"
      },
      {
        "type": "terminal",
        "terminalId": "term-abc123"
      }
    ],
    "locations": [
      {
        "path": "string",
        "line": "number (optional)"
      }
    ],
    "rawInput": "JSON value (optional)",
    "rawOutput": "JSON value (optional)"
  }
}</code></pre></td>
    </tr>
    <tr id="urlelicitation">
      <td><code>UrlElicitation</code></td>
      <td>Agent requests URL-based elicitation (direct user to a browser URL)</td>
      <td>🤖 Agent (requires -> <a href="#-responding-to-url-elicitation">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "mode": "url",
  "scope": { ... },
  "url": "string",
  "message": "string"
}</code></pre></td>
    </tr>
    <tr>
      <td><code>UsageUpdate</code></td>
      <td>Session usage metrics update (tokens, cost)</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "usage_update",
    "used": "number (tokens used)",
    "size": "number (max context size)",
    "cost": {
      "amount": "number",
      "currency": "string (e.g., 'USD')"
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>UserImageMessage</code></td>
      <td>An image sent from the client</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "user_message_chunk",
    "content": {
      "type": "image",
      "data": "base64 string",
      "mimeType": "string",
      "uri": "string (optional)",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>UserResourceLinkMessage</code></td>
      <td>A resource link from the client</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "user_message_chunk",
    "content": {
      "type": "resource_link",
      "name": "string",
      "uri": "string",
      "description": "string (optional)",
      "mimeType": "string (optional)",
      "size": "number (optional)",
      "title": "string (optional)",
      "annotations": { "audience": [], "priority": 1 }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>UserResourceMessage</code></td>
      <td>A resource sent from the client</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "user_message_chunk",
    "content": {
      "type": "resource",
      "resource": {
        "text": "string (if text resource)",
        "blob": "string (if blob resource)",
        "uri": "string",
        "mimeType": "string (optional)"
      },
      "annotations": { "audience": [], "lastModified": "string" }
    }
  }
}</code></pre></td>
    </tr>
    <tr>
      <td><code>UserTextMessage</code></td>
      <td>Message text sent from the client</td>
      <td>🤖 Agent</td>
      <td><pre><code class="language-json">{
  "sessionId": "string",
  "promptId": "uuid string",
  "update": {
    "sessionUpdate": "user_message_chunk",
    "content": {
      "type": "text",
      "text": "string",
      "annotations": {
        "audience": ["Role1", "Role2"],
        "lastModified": "ISO8601 string",
        "priority": "number"
      }
    }
  }
}</code></pre></td>
    </tr>
    <tr id="writetextfile">
      <td><code>WriteTextFile</code></td>
      <td>Agent requests to write to a text file</td>
      <td>🤖 Agent (requires -> <a href="#-write-to-file">respond()</a>)</td>
      <td><pre><code class="language-json">{
  "requestId": "uuid string",
  "sessionId": "string",
  "path": "string",
  "content": "string"
}</code></pre></td>
    </tr>
    </tbody>
</table>


## 📝 Logging

### 🔽 Level
Hermes defaults to `INFO` log level until configured via `setup()`.

Configure log levels and formats via the `setup()` function:
```lua
local hermes = require("hermes")
local LogFormat = hermes.LogFormat

hermes.setup({
  log = {
    notification = { level = vim.log.levels.ERROR }, -- Per-target config
    message = { 
      level = vim.log.levels.INFO,
      format = LogFormat.pretty  -- Each target has its own format
    },
  }
})
```

### 🎨 Format

Log formats can be configured per-target via `setup()`. Each target has its own format setting that defaults to "compact" if not specified:

```lua
local hermes = require("hermes")
local LogFormat = hermes.LogFormat

hermes.setup({
  log = {
    -- Each target has its own format (defaults to LogFormat.compact if not set):
    notification = { format = LogFormat.pretty },
    message = { format = LogFormat.json },
    file = { format = nil },  -- nil = use default (LogFormat.compact)
  }
})
```

Available formats:
- **pretty** - Human-readable with colors and formatting
- **compact** - Condensed single-line format (default)
- **full** - Complete information including timestamps and metadata
- **json** - Machine-readable JSON format

## 🏥 Health & Configuration details

Run the health check to see full diagnostics including Neovim version, binary status, platform info, download tools, log files, registry binaries, and configuration.
```
:checkhealth hermes
```

## 🔨 Building from Source

If your platform is not in the supported or you'd rather build it yourself, you can build from source:

**Requirements:**
- [Rust toolchain](https://rustup.rs/) (1.70 or later)

**Scripted**

Run the build command in Neovim:
  ```vim
  :Hermes build
  ```

  This will:
  - Compile the Rust code with `cargo build --release`
  - Install the resulting binary in the correct location

**Manual** 

```bash
git clone https://github.com/Ruddickmg/hermes.nvim.git
cd hermes.nvim
cargo build --release

# Copy target/release/libhermes.* to your Neovim data directory
```

> [!NOTE]
> Hermes can pre-render icons during the build step to avoid having to do so at runtime.
>
> Using the build script:
> ```vim
> :Hermes build with-icons
> ```
>
> Or building manually:
> ```bash
> cargo build --release --features with-icons
> ```

## 📋 TODO:

-- functionality
- [x] [session-options](https://agentclientprotocol.com/rfds/session-options)
- [ ] Support "unstable"/proposed ACP methods
  - [ ] [Fork sessions](https://agentclientprotocol.com/rfds/session-fork)
  - [ ] [Agent Extensions via ACP Proxies](https://agentclientprotocol.com/rfds/proxy-chains)
  - [ ] [ACP over MCP](https://agentclientprotocol.com/rfds/mcp-over-acp)
  - [ ] [Represent deleted files in diff](https://agentclientprotocol.com/rfds/diff-delete)
  - [ ] [Configurable LLM Providers](https://agentclientprotocol.com/rfds/custom-llm-endpoint)
  - [ ] [End-Turn Token Usage](https://agentclientprotocol.com/rfds/end-turn-token-usage)

-- fixes
- [ ] Remove agoragentic-mcp from the list of acp agents and their default commands

-- nice to haves
- [ ] research RLM ([example](https://github.com/JaredStewart/coderlm))
