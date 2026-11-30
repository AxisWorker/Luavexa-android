# Luavexa interface motion

The editor keeps its existing Aurora colours, typography and layout. Motion
connects a tool or tab selection to the control that changed. It never moves
the viewport, panels, labels or hit targets.

Design read: a compact creation tool used repeatedly on Android. Energy 1,
rhythm 1, motion 2. The cyan selection rail is the shared motif: it grows under
the chosen tool and travels beneath the selected ribbon tab. Content changes
immediately; the indicator catches up in 180 ms. Repeated interaction retargets
from the current position.

| State | Treatment | Duration |
| --- | --- | --- |
| Tool or run-control hover / keyboard focus | Background tint | 100 ms |
| Pointer press | Icon scales to 96%, fixed hit target | 100 ms |
| Selected tool | Cyan rail grows beneath the label | 150 ms |
| Ribbon tab change | Cyan rail moves to the selected tab | 180 ms |
| Play / Stop availability | Icon brightness follows real enabled state | 150 ms |

Disabled controls cannot activate or shrink on press. Selection fill, icon
brightness and visible keyboard focus remain as static cues. Widget metadata
names the controls for accessibility.

The existing Home **Reduce motion** checkbox disables these transitions for
the editor session as well as Home effects. Animation values snap to their
targets when enabled, including during a transition. No new dependencies,
timers, downloads or continuous animation are introduced. Egui requests frames
only while a value is changing.

Verification on a built app must cover rapid tab reversal, pointer and touch
presses, disabled Play/Stop, keyboard activation, and Reduce motion. Inspect
normal and slowed motion on desktop and the Android APK before declaring the
visual result verified.
