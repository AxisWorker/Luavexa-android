# Luavexa compatibility boundaries

The live tool schema is the contract for this connection. Luavexa uses its own
editor/runtime implementation and has measured gaps described in the repository's
`docs/ENGINE-GAPS.md`. Class/member presence alone does not prove full behavior.

When a Roblox API is unfamiliar or essential to a feature, check current official
documentation and the available Luavexa implementation/evidence. Use a small
bounded runtime test in the correct context. If documentation lookup is unavailable,
state the uncertainty rather than inventing a method or return value.

Important operational differences:

- The HTTP server addresses one Luavexa window. The desktop stdio bridge adds
  `rustudio_windows` / `rustudio_use_window`; official Studio's `studio_id` is not
  an argument to Luavexa's edit tools.
- Use `run_luau` with `edit`, `server` or `client`, not another server's
  `execute_luau`/`datamodel_type` convention. Edit is unavailable during Play.
- Client context requires a player test. Server-only Run has no client.
- Normal scene edit tools act on the edit document. A successful runtime mutation
  is temporary and is not a saved implementation.
- First-run character behavior depends on downloaded Studio content/player scripts.
  Inspect readiness and Output before blaming custom movement code.
- Live data access is a separate configuration decision. Memory-only test data is
  not evidence of persistence to Roblox services.
- Local paths and assets are resolved on Luavexa's host/device. Do not assume an
  Android app can read the AI client's desktop files.
- Generative meshes, automatic cloud publishing, Studio-only skill APIs and
  multi-client test controls from other MCP servers are available only if actually
  advertised. Do not synthesize them from documentation for another product.

On a live Team Create place, inspect connection, drafts and unsynced edits.
Submitting edits and observing local state is not the same as server acceptance
or confirmation that a collaborator sees them. Use the available wait/status
tools and report limits in the evidence.
