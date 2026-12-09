# cxplr — Code Explore

Learn an unfamiliar repository top-down. cxplr maps a project's components, how they
interact and its main data flows, then lets you drill into any component, down to the
cited source lines, in a local web UI.

- **Maps at every level**: system, component, sub-component…, each with interactions,
  data flows and `file:line` evidence checked against the code; hide components you do
  not need to declutter a map.
- **Full-project indexing** up front (`--index`), optionally limited to the code's file
  types (`--file-types rs,toml`), with a live progress bar and model stats (tokens,
  cache share, context used of the window) per running exploration, then browsing
  straight from a content-addressed cache that survives commits.
- **Simulation**: watch N inputs travel a data flow; generate concrete example inputs
  that take different branches, with the data at every step.
- **Code walkthrough**: step forward and back (or autoplay) through the code one example
  input runs, with notes and values at each step, while the map follows along: tokens
  between components, and into a component's own map and back out.
- **Source viewer** with tabs that keep their place, a functions/classes outline, find
  in file and across the repository, syntax highlighting and code navigation through
  language servers (Rust, Python, TS/JS, Go, C/C++, Scala), with text-search fallback.
- **Ask questions** inline under selected code or about the current map; follow-ups
  continue the same agent session.
- **Atlas**: every map as Markdown in `.cxplr/atlas/`, plus a Codex / Claude Code skill
  so your other sessions can use it.
- **Native Claude**: Anthropic Messages streaming with browser OAuth login or an API
  key, repository-confined tools and persisted conversations—no agent CLI required.
- **Any OpenAI-compatible model**: the same built-in agent over Chat Completions, for
  OpenAI, OpenRouter, vLLM, llama.cpp, Ollama, LM Studio and the like, local or remote.
- **Separate models for indexing and questions**, e.g. a cheap or local model for the
  maps and a stronger one for questions, whose sessions start from the atlas.
- **Reasoning effort per role** (`--effort`, `--ask-effort`): a quick index and careful
  answers, mapped to each engine's own control (Codex effort, Claude Code `--effort`,
  Claude adaptive thinking, `reasoning_effort`).
- **Guided setup**: `cxplr --configure` (also on first launch) picks and checks the
  engines, models and efforts and saves them globally.

The exploration is done by [Codex](https://github.com/openai/codex) (default),
[Claude Code](https://docs.anthropic.com/en/docs/claude-code), a native Anthropic
Messages client, or any OpenAI-compatible model, in read-only sessions that form a tree
mirroring the map (see [Engines](#engines) and [Sessions](#sessions)).

## Requirements

- Linux or macOS (x86_64 or arm64).
- One engine, logged in:
  - `codex` on `PATH` with `codex app-server` (experimental in Codex 0.166), or
  - `claude` (Claude Code) on `PATH`, with `--restricted` (Claude Code 2.1.3xx;
    `claude update` otherwise), for `--engine claude`, or
  - an Anthropic API key or Claude subscription OAuth login for `--engine anthropic`;
    neither agent CLI is needed (see [Native Anthropic](#native-anthropic)), or
  - an OpenAI-compatible server whose model supports tool calling, for `--engine openai`
    (see [OpenAI-compatible](#openai-compatible)).

  cxplr stops with a clear error if the selected CLI is missing or too old. CLI model
  and reasoning settings come from that engine's config unless `--model` is given.
- Optional: language servers for code navigation (see [Source viewer](#source-viewer)).

## Configuration

`cxplr --configure` sets up the global configuration interactively. The first
interactive launch without a configuration runs it too, then carries on with the
command you started.

1. **Engine that makes the maps.** Each engine is listed with what was found: `codex`
   and whether it is logged in, `claude`, a Claude sign-in or key for `anthropic`
   (offering the browser sign-in when there is none), and the server for `openai`.
2. **Its model.** For `openai`: the server URL, an optional API key (typed hidden), then
   the models the server lists, by number or name. A server with one model needs no
   choice.
3. **Optionally, another engine or model for questions, example inputs and
   walkthroughs** (see [Separate models](#separate-models-for-indexing-and-questions)).

The result goes to `$XDG_CONFIG_HOME/cxplr/config.toml` (default
`~/.config/cxplr/config.toml`), written with mode 0600 because it can hold an API key:

```toml
engine = "openai"
ask_engine = "codex"
openai_base_url = "http://localhost:8080"
```

Keys: `engine`, `model`, `effort`, `ask_engine`, `ask_model`, `ask_effort`,
`openai_base_url`, `openai_api_key`.
Command-line flags override them, and `$OPENAI_BASE_URL`, `$OPENAI_API_KEY` and
`$OPENAI_MODEL` override the OpenAI settings. A configured model belongs to its engine:
`--engine claude` with a configured `openai` model uses Claude's default, not that
model. Runs without a terminal (services, CI) or with engine flags never start the
wizard; without a configuration they use Codex.

## Engines

| | `--engine codex` (default) | `--engine claude` | `--engine anthropic` | `--engine openai` |
| --- | --- | --- | --- | --- |
| Runs | one long-lived `codex app-server` | `claude -p` per turn | native Rust agent and Anthropic Messages streaming | the same native agent over Chat Completions |
| Account | your Codex login | your Claude Code login | cxplr OAuth login, OAuth access token, or Anthropic API key | `$OPENAI_API_KEY`, if the server needs one |
| Tools | read-only shell commands | `Read`, `Grep`, `Glob` | bounded file reads, regex search, globs and directory listings | same as `anthropic` |
| Isolation | read-only sandbox, approvals off, integrations disabled | restricted tools, no MCP servers or user/project settings | no shell, code execution, hooks, plugins or project configuration; tools confined to the repository | same as `anthropic` |
| Sessions | Codex threads (`codex resume <id>`) | Claude Code sessions (`claude --resume <id>`) | private JSON histories in the cache; resumed by cxplr | same as `anthropic` |
| `--model` | Codex model | Claude model or alias (`sonnet`, `opus`, …) | full Anthropic model id; default `claude-sonnet-5-5` | model id; default `$OPENAI_MODEL` or the server's only model |

```sh
cxplr --engine claude --index      # map the project with Claude Code
cxplr --engine claude --model opus # browse and ask with Opus
```

Each engine has its own cache keys and sessions: maps made with one show as stale under
the other until refreshed, and sessions are never shared across engines. Maps made by
Codex before this option existed keep their keys.

### Separate models for indexing and questions

Indexing reads a lot of code and runs once; questions need careful reasoning but read
little. `--ask-engine` and `--ask-model` give questions, example inputs and code
walkthroughs their own engine or model, while `--engine` / `--model` make the maps:

```sh
# map with a local model, ask with Codex
cxplr --engine openai --openai-base-url http://localhost:8080 --ask-engine codex --index
# cheaper model for the index, stronger one for questions
cxplr --engine claude --model sonnet --ask-model opus
```

Without them, questions fork the session of the map you are viewing, which has already
read that code. With another engine or model, that session cannot be reused (it belongs
to another engine, or its prompt cache is for another model), so each new conversation,
example run and walkthrough starts a session seeded with the atlas instead: the pages of
the system map, the maps above the current one and the current map (about 60k
characters at most, keeping the system and current pages first). Follow-ups continue
that session. In the A/B test this used fewer tokens than forking the index session,
with answers as good. `--ask-model` alone switches the model on the indexing engine;
`--ask-engine` alone uses that engine's default model. Cache keys depend only on the
indexing engine and model, so changing the ask side never invalidates maps.

### Reasoning effort

`--effort` sets how hard the indexing engine reasons and `--ask-effort` does the same for
questions, example inputs and walkthroughs (also `effort` / `ask_effort` in the
configuration, and a question in `--configure`). Without them each engine uses its own
default. The word is passed to the engine, which checks it:

| Engine | Sent as | Levels | Default |
| --- | --- | --- | --- |
| `codex` | the turn's `effort` | whatever the model offers (e.g. `low`, `medium`, `high`) | `model_reasoning_effort` in your Codex config |
| `claude` | `claude -p --effort` | `low`, `medium`, `high`, `xhigh`, `max` | Claude Code's default (`--restricted` ignores your settings files) |
| `anthropic` | Claude 5 / Opus and Sonnet 4.6+: adaptive thinking with `output_config.effort`; older models: a thinking budget | `low`, `medium`, `high`, `xhigh`, `max`; `off` only before Claude 4.6 | the API's default (current models always think) |
| `openai` | `reasoning_effort` | the server's; e.g. OpenAI `minimal`…`high`, llama.cpp chat templates such as Qwen's `none` (thinking off), `low`, `medium`, `xhigh` | the server's |

```sh
cxplr --effort low --ask-effort high      # quick index, careful answers (Codex)
cxplr --engine openai --effort none       # a local Qwen without thinking: faster index
```

On a llama.cpp server running Qwen, `--effort none` mapped a small test repo in 27 s
instead of 43 s, with 1014 output tokens instead of 1850. Another effort alone keeps the
indexing engine and model, so questions still fork the map's session (only another engine
or model starts atlas-seeded sessions). The effort is recorded on each map and shown with
its model; it is not part of the cache keys.

### Native Anthropic

Sign in with your Claude subscription through the browser, then index without an
external agent process:

```sh
cxplr --anthropic-login
cxplr --engine anthropic --index
```

Login uses Anthropic's authorization-code OAuth flow with PKCE. cxplr opens the
authorization page and waits for the redirect to `http://localhost:54545/callback`
(port 54545 must be free). For a remote/headless machine, paste the full redirect URL
or `code#state` into the terminal instead; input is hidden and state is checked.
Ctrl-C cancels. Access and refresh tokens are stored atomically in
`$XDG_CONFIG_HOME/cxplr/anthropic.json` (default `~/.config/cxplr/anthropic.json`),
with file mode 0600. Stored logins refresh automatically before expiry; refreshes
are serialized across concurrent jobs and cxplr processes.

Credential precedence is `ANTHROPIC_OAUTH_TOKEN`, then `ANTHROPIC_API_KEY`, then
cxplr's saved login. Environment access tokens are not refreshed. An API key uses
ordinary pay-per-token Messages requests:

```sh
export ANTHROPIC_API_KEY='your-api-key'
cxplr --engine anthropic --model claude-sonnet-5-5 --index
```

cxplr never reads or rotates Claude Code's credentials. The OAuth transport follows
[oh-my-pi's Anthropic integration](https://github.com/can1357/oh-my-pi/blob/main/packages/ai/src/providers/anthropic.ts):
Claude Code's OAuth headers, identity and billing fingerprint, prefixed tool names,
and prompt caching. This is a third-party compatibility integration, not an
Anthropic-supported API contract for subscriptions; availability remains subject to
Anthropic's policies and client checks. `CXPLR_CLAUDE_CODE_VERSION` overrides the
pinned wire version; otherwise cxplr adopts a newer minimum once if Anthropic
explicitly requires one. API-key mode sends none of the Claude Code OAuth identity.
Attribution is in `LICENSE-oh-my-pi`.

The native agent can read numbered file ranges, search with bounded regexes, glob
files and list directories. It cannot execute commands or change the repository.
Searches and listings respect ignore files; explicit reads may open ignored files
inside the repository. Tool-state directories and symlink escapes are refused.
Output is capped so one tool call cannot dump an entire large project into context.
Final answers are schema-validated before cxplr verifies their citations. Usage
totals include uncached input, cache writes and cache reads; the displayed cached
portion is cache reads only.

### OpenAI-compatible

`--engine openai` runs the same built-in agent as `--engine anthropic` (same tools,
histories, forks and answer checks) against any server that implements the Chat
Completions API with function calling:

```sh
# a local llama.cpp, vLLM, Ollama or LM Studio server
cxplr --engine openai --openai-base-url http://localhost:8080 --index

# OpenAI, or any hosted provider with an OpenAI-compatible API
export OPENAI_API_KEY='your-api-key'
cxplr --engine openai --model gpt-5.1 --index
OPENAI_API_KEY="$OPENROUTER_API_KEY" cxplr --engine openai \
  --openai-base-url https://openrouter.ai/api/v1 --model qwen/qwen3-coder --index
```

- **Base URL**: `--openai-base-url`, else `$OPENAI_BASE_URL`, else
  `https://api.openai.com/v1`. A bare host (`http://host:8080`) gets `/v1`; a URL with
  a path is used as given. Requests go to `<base>/chat/completions`.
- **Model**: `--model`, else `$OPENAI_MODEL`, else the server's model when
  `<base>/models` lists exactly one (typical for local servers); otherwise cxplr lists
  the choices and stops. The model is part of the cache keys.
- **Key**: `$OPENAI_API_KEY`, sent as a bearer token when set; local servers usually
  need none.
- The model needs tool calling (for llama.cpp, start `llama-server` with `--jinja`). If
  it writes the final JSON as text instead of calling `_answer`, cxplr accepts it when it
  matches the schema, and otherwise asks again up to twice.
- Reasoning text (`reasoning_content`) is shown as progress but not sent back. Usage is
  read from the response; cached prompt tokens appear when the server reports them.
- Repository code and tool outputs go to whatever server the URL points at.

## Install

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/fr3akX/cxplr/releases/latest/download/cxplr-installer.sh | sh
```

The installer downloads the prebuilt binary for your platform from the latest
[GitHub release](https://github.com/fr3akX/cxplr/releases), checks its checksum and
puts `cxplr` in `~/.cargo/bin` (it offers to add that to your `PATH`).

From source, with a Rust toolchain: `cargo install --git https://github.com/fr3akX/cxplr --locked`
(or `cargo install --path . --locked` in a checkout).

### Updates

At most every 6 hours, a cxplr installed by the installer checks GitHub Releases in the
background and prints a one-line notice when a newer version exists:

```
cxplr 0.14.0 is available (you have 0.13.0): run `cxplr --update`
```

`cxplr --update` downloads and installs it with the same installer; installed cxplr
skills are refreshed on the first start of the new version. `--no-update`, or
`CXPLR_NO_UPDATE=1`, skips the check. Builds from source are not checked; update them
by re-running `cargo install`.

### Releasing

Releases are built by GitHub Actions with [dist](https://github.com/axodotdev/cargo-dist)
(`.github/workflows/release.yml`, configured in `dist-workspace.toml`). To publish:

```sh
# bump `version` in Cargo.toml, then:
cargo build && git commit -am "Release 0.14.0"
git tag v0.14.0 && git push origin main v0.14.0
```

The tag triggers builds for the four targets and a GitHub release with the archives,
checksums and `cxplr-installer.sh`. After changing `dist-workspace.toml`, run
`dist generate` to update the workflow.

## Quick start

```sh
cxplr /path/to/repo --index   # map the project, then serve and open the browser
cxplr /path/to/repo           # later: browse the cache (opens the browser)
```

`--index` prints progress for each exploration and opens the browser when done.
The server listens on a free port, which is kept in the cache (`.cxplr/port`) and reused
by later runs of the project, so the browser's saved layouts and hidden components (kept
per address) stay; if that port is taken, the run uses another free one. `--port N`
picks one, `--no-open` skips the browser (it is not opened without a display either).
Browsing reads only from the cache and never runs the engine on its own: a level that has
not been explored shows **Explore now**, and a stale map offers **Refresh**.

## Indexing

| Option | Default | Meaning |
| --- | --- | --- |
| `--index` | | Index, then serve and open the browser |
| `--index-only` | | Index and exit (exit code 1 if any exploration failed) |
| `--depth N\|full` | 2 | Levels to map: 1 = system, 2 = system and its components, …; `full` = the whole hierarchy |
| `--jobs N` | 2 | Explorations running at the same time (1–16) |
| `--min-lines N` | 300 | Components with fewer text lines stay leaves (the source view covers them) |
| `--file-types TYPES` | all | Index only these file types: extensions or file names, e.g. `rs,toml` (see below) |
| `--skip-file-types TYPES` | none | Leave these file types out of indexing, e.g. `md,txt` |
| `--all-file-types` | | Forget the project's file-type filter |

The system map is explored first, then every explorable component, level by level.
Indexing is resumable and incremental: fresh maps are skipped, so re-running after an
interruption (Ctrl-C keeps finished maps) or a commit explores only what is missing or
changed. A common pattern is to index at depth 2 and deepen later; cached levels are
reused. For reference, `sre-agent` (≈850 files) indexed at depth 2 in about 16 minutes
with 9 explorations and 3.5M input tokens.

In a terminal, indexing shows a live display; finished maps print above it:

```
  ✓ cxplr — Code Explore › Browser exploration UI (1m12s, 10 nodes, 119k in (62% cached) / 3k out tokens) [2 queued, 2 running]
████▏                        1/7 maps · 84s · 3 running · 3 queued · 226k in (37% cached) / 3k out
  ⠦ cxplr CLI and lifecycle 9s · 1 calls · ctx 35k/475k (7%) · 35k in (0% cached) / 81 out · $ nl -ba src/main.rs
  ⠦ Browser exploration UI 9s · 1 calls · ctx 35k/475k (7%) · 35k in (0% cached) / 128 out · $ rg -n "fetch" web
```

- **Bar:** maps done out of those found so far (the total grows as deeper components are
  discovered), elapsed time, running and queued explorations, and token totals for the
  whole run, including the running ones.
- **One line per running exploration:** elapsed time, tool calls, the context in use
  against the model's window (`ctx`), tokens so far with the share served from the
  prompt cache, and the latest step.

Context is the size of the conversation at the latest model request. The window comes
from the engine: Codex reports it, Claude Code at the end of a turn, and OpenAI-compatible
servers when their model list includes it (llama.cpp, OpenRouter, vLLM); otherwise only
the size is shown. Without a terminal (pipes, CI), indexing prints plain lines as before.
The same live figures appear in the web UI while a map is explored and while a question,
example run or walkthrough runs, with a meter for the context window.

While serving, the terminal shows the same kind of display for what the browser starts:
a status line with the address, running and finished jobs and their tokens, one line
per running exploration, question, example run or walkthrough, and a line above for each
finished one:

```
  ✓ map · cxplr — Code Explore › Browser exploration UI (1m12s, 119k in (62% cached) / 3k out tokens)
serving http://127.0.0.1:41871 · 1 running · 1 done · 154k in (48% cached) / 3k out
  ⠦ question · where are maps cached? 9s · 1 calls · ctx 35k/475k (7%) · 35k in (0% cached) / 81 out · $ rg -n "cache" src
```

A component becomes a leaf when it is not explorable, is an external system or actor,
has fewer than `--min-lines` lines, has no files of the indexed types, or covers no
fewer files than the map it appears in. The last rule guarantees that even `--depth
full` terminates. Full depth can mean dozens to hundreds of explorations (each
typically 2–7 minutes and 150–700k input tokens); raise `--min-lines` to keep the
hierarchy coarser.

### File types

By default every file counts. In a Rust project you may not want documentation, notes or
data mapped as components; limit indexing to the code:

```sh
cxplr --index --file-types rs,toml           # only Rust sources and Cargo files
cxplr --index --skip-file-types md,txt       # everything except Markdown and text
```

Types are extensions or whole file names (`py,Dockerfile`), separated by commas,
case-insensitive. The filter decides which files a component consists of:

- the agent is told to read and cite only those files and not to make components or
  flows for others;
- the cache's content keys and staleness use only those files, so editing `README.md` or
  `docs/` does not make maps stale;
- component sizes for `--min-lines` count only those files, and components with none of
  them stay leaves.

The filter is saved for the project in `<cache>/files.json` and used by every later run,
including browsing, until changed: giving either flag replaces it, `--all-file-types`
removes it. cxplr prints the active filter at startup, and refuses one that matches no
files. Changing it changes which files the maps cover, so maps whose files changed go
stale. The source viewer, search and questions are not limited.

## The map

| Level | Shows |
| --- | --- |
| System | Main components, datastores, external systems and actors; 2–6 end-to-end data flows |
| Component (repeatable) | Internal modules, classes and functions, and how they handle the component's interfaces |
| Source | The exact file and line behind every claim, plus directory browsing |

- Click a box or arrow: summary, paths, interactions and evidence in the **Details** tab.
- Double-click a box, or **Explore inside**: open that component's map. Breadcrumbs go
  back up. Box labels show whether the inner map exists: **open ›** (fresh), **open
  (stale) ›**, **explore ›** (not explored yet).
- Click a data flow: its steps are highlighted and numbered on the map.
- Click a citation or path: source viewer at that line. ✓ marks citations whose file
  and line exist; `!` marks ones that failed the check. References the model got wrong
  are listed under **Diagnostics**.
- Drag a box to move it when labels overlap; edges follow. Positions are kept per map
  in browser storage; **Reset layout** discards them.
- Hide components you do not need (an external service, a logging sidecar): **hide** next
  to it under **Components**, **Hide from map** in its details, or `H` with the box
  selected. The box and its arrows leave the map and the rest is laid out again; it is
  listed under **Hidden** with **show** / **show all**. Hiding is a view setting, kept per
  map in browser storage (across commits): maps, the atlas, questions and indexing still
  include the component. Flows and simulations skip steps that touch a hidden component,
  and code walkthroughs light up only visible components.
- A stale map shows which files changed since it was made; **Refresh** updates it
  (see [Sessions](#sessions)). **Re-explore** maps a fresh level again.
- Mouse wheel zooms, dragging the background pans, **Fit** or `F` fits the map, the
  **Edge labels** checkbox hides labels, `Esc` clears the selection.

## Simulation

Simulations run on any map that has data flows, from the **Details** tab:

1. Under **Data flows**, set **Inputs** (1–20, default 5) and **Speed** (slow,
   normal, fast).
2. Click **▶** next to a flow. Tokens travel its steps, staggered, pausing at each
   box; the step list highlights the current step and counts inputs that reached the
   end. **■ Stop** ends the run.
3. A step whose target has its own map shows **Follow inside <component> ›**: it opens
   that map and plays the flow there that involves the component the input came from.

**Example inputs** show different branches rather than identical tokens:

1. Click a flow's name to select it.
2. Under **Example inputs**, click **Generate example inputs**. The engine (read-only, about
   1–3 minutes) writes 2–5 concrete inputs that take different paths: the normal path,
   rejections, failures, retries, only where the code really branches. The result is
   cached; **Regenerate** asks again.
3. **▶ Play N examples** plays them all, or ▶ beside one scenario plays just that one.
   Each has its own lettered token and route, the panel shows its current step and the
   data at that step, and every step cites the code that decides it.

Simulation shows paths and data, not timing or throughput.

### Code walkthrough

Step through the code one example input actually runs, like a debugger you move by hand:

1. Generate example inputs for a flow (above), then click **Walk through code** under one
   of them. The engine (read-only, about 1–3 minutes) follows that input from where it
   enters the repository to its outcome: 8–40 steps, each a line range with what happens
   there, which way a branch goes and why, and the concrete values at that point. Every
   range is checked against the files; the result is cached, and the button then reads
   **Step through code · N steps**.
2. The source viewer docks to the right so the map stays visible; drag its left edge to
   resize it (the width is remembered) and the map fits into the space left. Each step
   opens its file in a tab, highlights its lines and shows a note under them. On the
   map, the component whose paths contain the file is lit (the bar shows its name); a
   step into another component sends a numbered token along the arrow between them
   (backwards when stepping back), arrows walked so far stay highlighted with their step
   numbers, and components the walk never visits are dimmed.
3. **Across map levels.** With **Follow** on (the default), when the walk enters a
   component that has its own map, the map opens it once the token arrives and the walk
   continues on its sub-components; when the walk leaves that component, the map steps
   back out and the token starts from the component it left. **Into ‹component› ›** and
   **‹ Out** do the same by hand (with Follow off, the walk still steps out when the code
   leaves a map it entered). The walk never goes above the map it started on.
4. **▶ / ◀** in the bar or the note, or `]` / `[` (`J` / `K`), move forward and back.
   **⏵ Play** (`Space`) steps on by itself, `slow`, `normal` or `fast`, waiting for each
   token and map change; any manual step pauses it. `Esc` leaves the walkthrough and
   keeps the viewer open.

Walkthroughs are keyed by the content of the map's files, like example inputs: after
the code changes, generate the example inputs and the walkthrough again.

## Source viewer

Opens from any citation or path. Syntax highlighting is bundled (highlight.js, no
network access); directories can be browsed from the breadcrumb.

- **Tabs:** each file opens in its own tab, and a tab keeps its scroll position and
  inline threads while you look elsewhere. Following a citation out of a thread opens
  the cited file next to it; the thread's tab is still where you left it (● marks tabs
  with threads). Close a tab with ✕ or a middle-click. Closing the viewer keeps the
  tabs; the least recently used is closed beyond 20.
- **‹ / ›** or Alt+←/→ walk the navigation history across tabs, back to the exact
  scroll position. `Esc` closes the side pane, then the viewer.
- **Outline** (left pane, toggled from the header): the file's functions, classes,
  methods and other declarations, nested, with a filter; click one to jump to it, and the
  one you are reading is highlighted. It comes from the language server when one is
  running; until then, and for other files, name patterns cover Rust, Python, JS/TS, Go,
  Java/Kotlin/C#/Swift, C/C++, Ruby, PHP, shell and Markdown headings. The footer says
  which.
- **Find:** Ctrl/⌘+F searches the open file and highlights every match (Enter / Shift+Enter
  step through them); **In repo** (or Alt+Enter) lists matches across the repository,
  respecting `.gitignore`. Both ignore case unless the query has a capital letter.
- Click a name: the side pane shows its signature/docs, its definitions and, on
  request, references. Ctrl/⌘-click jumps straight to a single definition.
- The header chip shows the language server state (`starting…`, `indexing…`, ready,
  `unavailable`). Files without a server (YAML, shell, configs, …) or with a failed
  server fall back to whole-word text search across the repository.

Language servers are found on `PATH` and started on first use, one per language, with
the repository as workspace:

| Language | Servers tried |
| --- | --- |
| Rust | `rust-analyzer` (build scripts, proc macros and check-on-save disabled) |
| Python | `pyright-langserver --stdio`, `basedpyright-langserver --stdio`, `pylsp`, `jedi-language-server` |
| TypeScript / JavaScript | `typescript-language-server --stdio` |
| Go | `gopls` |
| C / C++ | `clangd` |
| Scala (`.scala`, `.sc`, `.sbt`) | `metals` (build import off; see [Scala](#scala)) |

Override or add one with `--lsp LANG=COMMAND` (repeatable); `--lsp python=` disables a
language and `--no-lsp` disables all. For example, pyright without a global install:

```sh
cxplr /path/to/repo --lsp "python=npx -y -p pyright@1 pyright-langserver --stdio"
```

Language servers can run project tooling (`gopls` runs `go list`, TypeScript loads
tsconfig plugins, Metals with `--lsp-import-build` runs the build); use `--no-lsp` for
repositories you do not trust.

### Rust

A rustup installation puts only a proxy `rust-analyzer` on `PATH`; until the component
is installed it fails with “Unknown binary 'rust-analyzer' in official toolchain” and
the viewer falls back to text search. Install it once:

```sh
rustup component add rust-analyzer
rust-analyzer --version
```

cxplr then picks it up automatically (`language server: rust = rust-analyzer` at
startup). On first use it loads the whole Cargo workspace, which can take from seconds
to over a minute; clicks before the chip leaves `indexing…` may return nothing. Because
build scripts and proc macros are disabled, items generated by macros or build scripts
(e.g. `serde` derives, `include!` of build output) may not resolve. Another binary or
toolchain:

```sh
cxplr /path/to/repo --lsp "rust=$HOME/.local/bin/rust-analyzer"
cxplr /path/to/repo --lsp "rust=rustup run nightly rust-analyzer"
```

### Scala

Install Metals with [coursier](https://get-coursier.io) (needs a JDK):

```sh
cs install metals
```

By default cxplr declines Metals' build import, so nothing in the project runs: the
outline, highlighting and hover within a file work, while definitions and references
across files fall back to text search. `--lsp-import-build` imports the build (sbt,
Mill, Gradle, … through Bloop, with Metals' bundled sbt launcher if sbt is not
installed). That runs the build definition, downloads dependencies and compiles, which
can take minutes the first time; afterwards definitions and references work across the
project. Once imported (`.bloop/` exists), Metals reconnects to that build on later
starts even without the flag; delete `.bloop/` and `.bsp/` to go back.

Metals keeps its state in `.metals/` (and the import adds `.bloop/`, `.bsp/` and the
build's `target/` directories). cxplr leaves `.metals/`, `.bloop/`, `.bsp/` and
`.scala-build/` out of maps, search and listings, so a running language server never
makes maps stale; `target/` is normally gitignored and is then excluded as well.

## Asking questions

**About code, inline.** Select lines in the source viewer and click the **Ask about
lines…** button that appears (or **Ask about selection** in the header; without a
selection it covers the whole file). A thread opens right under the selection, code
review style: ask, read the answer, ask follow-ups in place (Ctrl+Enter sends). Each
thread is its own conversation, stays attached to its lines when you reopen the file,
and ✕ hides it.

**About the map.** The **Ask** tab sends a question with the current map and the
selected component, and lists all code threads (click one to jump to it).

A conversation's first question forks the session that explored the current map;
follow-ups continue that session, so the agent remembers what it read and answered (a
follow-up typically runs few or no commands, with most input cached). The Ask tab's
**Conversation** chip shows this; its ✕ starts a new conversation from the map you are
on. Answers are Markdown; every `path:line` opens the source viewer, and citations are
checked against the files like map evidence. Conversations live in the page and are
cleared on reload; their sessions remain.

## Atlas and the skill

Every cached map is also written as Markdown to `.cxplr/atlas/`, laid out like the map
hierarchy, for people and other agents:

```
.cxplr/atlas/README.md                 # system: summary, components, interactions, flows
.cxplr/atlas/<component>/README.md     # one page per explored component
```

Each page has a **Status** line (fresh, or stale with the changed files), a table of
components with their paths and links to deeper pages ("not explored" where there is
none), interactions, data flows and `path:line` citations. The atlas is rebuilt when
cxplr starts, after indexing and after each exploration from the browser.

```sh
cxplr --install-skill                  # $CODEX_HOME/skills/cxplr/SKILL.md (default ~/.codex)
cxplr --engine claude --install-skill  # $CLAUDE_CONFIG_DIR/skills/cxplr/SKILL.md (default ~/.claude)
```

The skill tells any Codex or Claude Code session in a repository with
`.cxplr/atlas/README.md` to orient from the atlas before exploring: start at the system
page, follow links to the relevant component, open citations before relying on them, and
read the changed files of stale pages directly. The agent decides when to load a skill,
so this is guidance, not enforcement. cxplr refreshes installed skills when it starts.

## Sessions

```mermaid
flowchart TD
  S["system map session"] -->|fork| C1["component session"]
  S -->|fork| C2["component session"]
  C1 -->|fork| D["deeper component session"]
  C1 -->|fork| Q["question threads / example inputs"]
```

- The system map is explored in a new session; each component in a **fork** of the
  session of the map it appears in. It starts with its ancestors' exploration in
  context (and largely in the provider's prompt cache), while siblings still run in
  parallel.
- A stale map is refreshed **inside its own session**: the agent gets the exact list of
  changed files, re-reads them and returns the updated map instead of exploring from
  scratch. If that session no longer exists, the map is explored afresh.
- Questions, example inputs and walkthroughs fork the session of the map you are
  viewing, or, with `--ask-engine` / `--ask-model`, start a session seeded with the atlas
  (see [Separate models](#separate-models-for-indexing-and-questions)).
- CLI sessions are persisted by their agent and named `cxplr: <repo> › …`. Each map
  shows its session id; `codex resume <id>` or `claude --resume <id>` (from the
  repository directory) continues a CLI session interactively. With Claude Code,
  cxplr picks each id and creates a fork on its first turn.
- Native Anthropic and OpenAI-compatible sessions are private JSON histories in
  `<cache>/anthropic-sessions/` and `<cache>/openai-sessions/`. Forks copy the parent's
  completed exchanges; follow-ups and refreshes resume them, including after
  restarting cxplr. They are not Claude Code transcripts and cannot be opened with
  `claude --resume`.
- `--forget-sessions` deletes every session of the selected engine that cxplr created
  for the project; cached maps stay, and later work starts new sessions.

## Cache

Everything lives in `.cxplr/` inside the explored directory. It contains its own
`.gitignore`, so git ignores it; `--cache-dir` puts it elsewhere, e.g. for read-only
checkouts.

| Path | Contents |
| --- | --- |
| `maps/<key>.json` | One map per key |
| `scopes/<hash>.json` | Latest map of a scope: its paths, file manifest and session |
| `traces/<key>.json` | Example inputs per map content and flow |
| `walks/<key>.json` | Code walkthrough per example input |
| `sessions.json`, `sessions-claude.json`, `sessions-anthropic.json`, `sessions-openai.json` | Per-engine session registries (for `--forget-sessions`) |
| `files.json` | The project's file-type filter (`--file-types`, `--skip-file-types`) |
| `anthropic-sessions/<id>.json`, `openai-sessions/<id>.json` | Private conversation histories of the built-in agent |
| `atlas/` | The Markdown atlas |

A map's key is its scope plus the content of every file it covers (git blob hashes of
the working tree), the prompt version, the engine and the model. So:

- a component keeps its map across commits, branches and uncommitted edits that do not
  touch its files; committing changes you already had uncommitted invalidates nothing;
- when its files change, the last map is still shown, marked stale with the exact files
  added, removed or changed, until **Refresh** or the next `--index`;
- going back to earlier content (e.g. an older branch) finds that content's map again.

Delete `.cxplr/` to start over.

## Trust model

- Maps, answers and example inputs are model-generated. ✓ on a citation means the file
  exists inside the repository and has that line; it does not prove the claim.
- Codex sessions run read-only (`sandbox: read-only`) and never ask for approval (any
  request that slips through is declined), with hooks, plugins, apps, memories and
  browser/computer tools disabled. They can still run read-only commands, including
  scripts in the target repository. A trusted project's `.codex` configuration still
  applies.
- Claude Code sessions run with `--restricted` and only the `Read`, `Grep` and `Glob`
  tools (`--permission-mode dontAsk`, no permission prompts): they cannot run commands,
  use MCP servers or load hooks and other settings from `~/.claude` or the repository's
  `.claude/`. Managed (enterprise) settings still apply, and the repository's
  `CLAUDE.md` is read as context.
- Native Anthropic exposes only repository-confined read/list/search tools. It
  never executes repository code or loads project hooks, skills or MCP servers.
  Code and tool outputs are sent to Anthropic. Native session files contain the
  resulting conversation and source excerpts, are mode 0600, and can be removed
  with `--engine anthropic --forget-sessions`.
- The web server listens on loopback by default; the source endpoint only serves paths
  that resolve inside the repository, and symlinks leading outside are refused.

## Command-line reference

```
cxplr [REPO] [OPTIONS]
```

| Option | Default | Meaning |
| --- | --- | --- |
| `REPO` | `.` | Repository (or directory) to explore |
| `--index` / `--index-only` | | Index then serve / index and exit (see [Indexing](#indexing)) |
| `--depth N\|full`, `--jobs N`, `--min-lines N` | 2, 2, 300 | Indexing scope and parallelism |
| `--port N` | saved for the project, else free | Web UI port (see [Quick start](#quick-start)) |
| `--host ADDR` | 127.0.0.1 | Address to listen on; keep it on loopback |
| `--no-open` | | Serve without opening the browser |
| `--engine codex\|claude\|anthropic\|openai` | configured, else `codex` | Agent that explores (see [Engines](#engines)) |
| `--model NAME` | CLI config / `claude-sonnet-5-5` / `$OPENAI_MODEL` | Model; CLI Claude also takes aliases (`sonnet`, `opus`) |
| `--effort LEVEL` | configured, else engine default | Reasoning effort for indexing (see [Reasoning effort](#reasoning-effort)) |
| `--openai-base-url URL` | `$OPENAI_BASE_URL` or OpenAI | OpenAI-compatible API root for `--engine openai`; key from `$OPENAI_API_KEY` |
| `--ask-engine ENGINE` | `--engine` | Engine for questions, example inputs and walkthroughs |
| `--ask-model NAME` | `--model` (same engine) | Model for questions, example inputs and walkthroughs |
| `--ask-effort LEVEL` | `--effort` (same engine) | Reasoning effort for questions, example inputs and walkthroughs |
| `--codex PATH` | `codex` | Codex executable (run as `codex app-server`) |
| `--claude PATH` | `claude` | Claude Code executable (run as `claude -p`) |
| `--anthropic-login` | | Browser OAuth login for native Anthropic; saves refreshable credentials and exits |
| `--timeout-mins N` | 20 | Limit for one exploration, question or example run |
| `--cache-dir DIR` | `REPO/.cxplr` | Cache location |
| `--lsp LANG=COMMAND` | auto | Language server per language (`rust`, `python`, `typescript`, `go`, `c`, `scala`); empty command disables |
| `--no-lsp` | | Disable language servers; navigation uses text search |
| `--lsp-import-build` | | Let Metals import the Scala build for full navigation (runs the build tool) |
| `--forget-sessions` | | Delete the selected engine's sessions cxplr created for `REPO` and exit |
| `--install-skill` | | Install the cxplr skill for the selected engine and exit |
| `--configure` | | Set up the global configuration interactively and exit (see [Configuration](#configuration)) |
| `--update` | | Install the latest release now (installer installs) and exit |
| `--no-update` | | Skip the check for a newer release (also `CXPLR_NO_UPDATE=1`) |
