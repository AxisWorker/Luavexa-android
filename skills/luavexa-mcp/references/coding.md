# Luau systems and review

Read existing scripts and their callers before changing ownership or startup.
Keep one owner for each gameplay state. Preserve working interfaces and the
project's current framework; introduce a dependency only for a concrete need.

## Execution belongs in the right place

Put authoritative rules and protected state on the server. Shared modules expose
only the data/functions both sides need; replicated modules are visible to the
client. LocalScripts handle client input, camera and presentation in a location
where they actually execute. A ModuleScript is loaded by a caller; it is not an
automatic startup script.

Inspect the project's real bootstrap and hierarchy rather than assuming a folder
name starts scripts. Handle players/characters already present when a system
starts and clean up connections, tasks and per-player state on removal or reset.

Keep reusable game rules testable without live services where practical. Inject
fallible dependencies at the boundary when it improves testing; do not build an
abstraction layer for a single trivial script.

## Validate gameplay boundaries

For each client request, verify payload types and bounds, the requesting player's
state, ownership, distance where relevant, and rate limits on the server. Reject
NaN and infinities in numeric inputs. Check an Instance's class and ancestry
instead of trusting a client-supplied reference. Compute damage, rewards and
inventory changes from server-owned state.

Treat touch/prompt events as triggers for a server check, not proof that an
action is valid. Keep expensive work bounded and handle repeated or out-of-order
requests without duplicating rewards or corrupting state.

## Data, lifecycle and failures

Keep load failure distinct from an empty record; a failed load must not become a
successful save of default data. Use the existing persistence approach, explicit
error handling and cleanup. A test session may use memory-only data even when the
same code accesses live services elsewhere. Verify which mode is active before
testing persistence; do not enable live data to make a test pass.

Use events for state changes and bounded waits for optional dependencies.
Understand startup and respawn ordering before replacing a missing value with an
infinite wait. Leave actionable errors visible.

Prefer a focused source change assembled from a fresh `get_source` result.
After `set_source`, read it back, check Output, restart the appropriate Play
context and exercise the changed behavior. Test a caller as well as the edited
module. A `run_luau` command with elevated edit privileges is not proof that the
same operation is allowed from a game Script or LocalScript.

## Review by consequence

Prioritize data loss, client-authoritative state and exposed credentials before
style. Explain a finding using the actual script/location, triggering input,
observable failure and a focused correction. Verify suspected API problems in
the current runtime instead of replacing code from a deprecated-name checklist.
