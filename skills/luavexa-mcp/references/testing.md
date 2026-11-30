# Reproduce, test and verify

Establish the failure before changing code: identify the place, runtime side,
input sequence, expected outcome and actual result. Collect the relevant source,
properties and fresh Output. Distinguish an asset/network warning from a proven
gameplay failure.

## Match the test to the change

| Change | Evidence to collect |
| --- | --- |
| Pure game rule | Normal, boundary and invalid-input assertions |
| Server/client system | Authoritative state plus visible client result |
| GUI/input | Actual activation, resulting state and a visual check |
| Map/physics | Spawn and traversal from the real player camera |
| Data | Active storage mode, failures and a real later-session read |
| Audio/animation | Actual load/playback and lifecycle behavior on the target device |

Use current modules and APIs, not a fabricated test-only replacement of the
requested feature. Keep temporary fixtures scoped and remove them when done.

## A bounded Play workflow

1. Read `session_info` and preserve a session the user already started.
2. Inspect the affected edit-time instances and source. Apply the focused change
   in edit mode and read it back.
3. Record the current Output cursor. Start `play` in the mode the behavior needs.
4. Confirm the available sides. Drive a finite `send_input` sequence and inspect
   the resulting state with an explicit `run_luau` server/client target.
5. Read new Output using `since`, capture the relevant view, and compare with the
   expected result. Exercise a failure/boundary case where the change needs it.
6. Stop the test you started, inspect the final edit state and clean up fixtures.

The steps are a useful default, not permission to stop another person's test or
change live data. Adapt to the user's existing test session and authorization.

## Diagnose without manufacturing success

Separate errors by side and subsystem. Read the actual caller and dependency
chain before changing several systems at once. Use a minimal probe that can
distinguish the leading explanations, then remove temporary instrumentation.

After a timeout or disconnected client, inspect state before replaying a write.
A call may have changed the place before its reply was lost. Retry only after
knowing whether the operation already happened.

Repeated lifecycle testing matters for intermittent issues; one successful
Play/Stop cycle does not establish stability. Desktop tests cannot certify a
device's GPU, audio backend, touch input or resume behavior. If no device or
connected runtime is available, label those checks as unverified.

Report implementation, executed checks, observations and remaining limitations
separately. Screenshots establish appearance, assertions establish the state
they checked, and a successful save call does not prove cross-session persistence.
