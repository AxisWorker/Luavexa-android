# Luavexa interface motion

The editor keeps its existing Aurora colours, typography and layout. Motion
connects a tool or tab selection to the control that changed. The viewport and
row hit targets stay fixed. Tree labels enter within their allocated rows;
property categories expand using measured, clipped content height.

Design read: a compact creation tool used repeatedly on Android. Energy 1,
rhythm 1, motion 3. The cyan selection rail is the shared motif: it grows under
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
| Explorer expansion / newly inserted items | Names and icons slide 18 points with a short stagger, fading to full opacity | 280 ms + up to 150 ms stagger |
| Explorer / Properties carets | Rotate through 90 degrees | 220–240 ms |
| Explorer selection | Highlight fills across the selected row | 200 ms |
| Properties categories | Measured, clipped height opens and closes | 220 ms |
| Properties selection | New values fade in | 280 ms |
| Dock panels and editor tabs | Content fades in when opened or revisited | 300 ms |
| Home cards | Settle into their frames, press inward, zoom thumbnails on hover | 120–340 ms |
| Native menus, windows and collapsible controls | Egui transitions enabled | 220 ms |

Disabled controls cannot activate or shrink on press. Selection fill, icon
brightness and visible keyboard focus remain as static cues. Widget metadata
names the controls for accessibility.

The existing Home **Reduce motion** checkbox disables these transitions for
the editor session as well as Home effects. Animation values snap to their
targets when enabled, including during a transition. No new dependencies,
timers, downloads or continuous animation are introduced. Egui requests frames
only while a value is changing. Explorer keeps its virtualized fixed-height
rows, hit targets, drag/drop and keyboard navigation. New-row entrance metadata
is capped at 128 rows per tree change. Search typing does not trigger stagger.
The 3D viewport does not fade during panel transitions.

Verification on a built app must cover rapid tab reversal, pointer and touch
presses, disabled Play/Stop, keyboard activation, and Reduce motion. Inspect
normal and slowed motion on desktop and the Android APK before declaring the
visual result verified.
