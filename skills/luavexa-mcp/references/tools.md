# Luavexa tool use

Read the live input schemas. Client prefixes vary, but the server names below
are Luavexa's names, not aliases for Roblox Studio's MCP.

| Need | Tools |
| --- | --- |
| Identify the window/place and permissions | `session_info` |
| Inspect instances and scripts | `get_tree`, `get_properties`, `get_source`, `grep_scripts` |
| Observe results | `read_output`, `screenshot`, `web_stats` |
| Edit the saved scene | `create_instance`, `clone_instance`, `move_instance`, `set_properties`, `set_source`, `delete_instances` |
| Execute a bounded diagnostic | `run_luau` |
| Exercise a running game | `play`, `stop`, `send_input`, `set_camera` |
| Local project/model import | `insert_model`, `apply_project` |
| Watch and reconcile project files | `file_sync_status`, `file_sync_diff`, `file_sync_attach`, `file_sync_apply`, `file_sync_detach` |
| Open or save | `open_place`, `open_roblox_place`, `join_team_create`, `save_place` |
| Inspect collaboration and drafts | `team_create_status`, `team_create_commit_drafts`, `team_create_discard_drafts`, `team_create_wait` |

`rustudio_windows` and `rustudio_use_window` are additional stdio-bridge tools.
They are not required by the direct HTTP endpoint. Technical `rustudio` identifiers
are retained for compatibility even though the product is named Luavexa.

## Paths and scoped reads

Instance paths are GetFullName-style paths such as `Workspace.Map.Door`; returned
`#...` IDs avoid ambiguity. A name containing dots/brackets needs the path syntax
advertised by the schema. Do not construct a guessed path from the display label.

Start with a shallow, limited query, for example:

```json
{"path":"Workspace","depth":2,"limit":100}
```

`get_source` line ranges are 1-based and inclusive. `grep_scripts` locates relevant
scripts; read those sources before editing. `read_output` returns a `next` cursor;
pass it as `since` to inspect new output without repeatedly loading the whole log.

## Context and side effects

`run_luau` uses `target: "edit"`, `"server"` or `"client"`. Edit is unavailable
while Play runs. `play` with `mode: "run"` provides a server without a client;
`mode: "play"` provides the normal player test. Verify available sides rather than
issuing a client diagnostic into Run mode.

Prefer `set_properties` and other structured tools for undoable scene edits.
Arbitrary Luau, network requests and live data writes are not a rollback strategy.
Use `undo` only for the edit stack you actually changed, not as a blind recovery
loop. Read the current state after an ambiguous failure.

Files belong to the machine running Luavexa. An absolute path on an AI client's
computer is not automatically present on an Android device. `insert_model` reads
a local model file, not a Creator Store asset ID. Do not invent an upload or
generative-asset tool when one is absent from the catalog.

`save_place` writes a local file and defaults to a copy; it is not a publishing
tool. Opening another place can replace the current document. Preserve unsaved
work instead of setting `discard_changes` merely to make a call succeed.

## Live projects and executable content

Inspect `team_create_status` before writing to a live place. Ordinary live edits
may reach collaborators; script edits create drafts. Commit only the intended
scripts within the user's authorized scope. Follow a commit with
`team_create_wait`, then inspect status and source. A submitted commit is not yet
proof that every change was accepted.

File Sync can keep applying later file changes, including to a live place.
Inspect `file_sync_diff` and the proposed attach mode before enabling it.
`load_plugin` executes code immediately. Inspect its source and provenance before
loading it; asset inspection does not authorize executing embedded scripts.
