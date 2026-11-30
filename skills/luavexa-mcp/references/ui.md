# Game interface, input and animation

This guide concerns the open place's GUI and presentation. Changing a ScreenGui
does not change the native Luavexa editor application.

Inspect existing ScreenGuis, controllers, input bindings and the project's design
direction. Decide what the player must see and do in each state before adding
components. Retain a coherent type/spacing/color system and use motion to explain
a transition or action rather than filling the screen with perpetual effects.

## Layout and interaction

Use containers and sizing rules that tolerate the target screen, longer text and
the device's safe area. Inspect the actual PlayerGui in Play; StarterGui describes
the template, not every runtime GUI. Check layering and whether invisible or
offscreen objects intercept input.

Provide readable contrast, legible type and adequate touch targets. Make labels
and icons communicate selection or disabled state without relying on animation
alone. Every button needs a real behavior and feedback based on the result.
Represent loading, empty, error and success states accurately.

Check input ownership across the game camera, touch controls, text entry and
menus. Use the project's existing bindings and controllers. A mouse-driven test
does not certify touch gestures or soft-keyboard behavior on Android.

## Motion and assets

Choose durations and movement for the size/frequency of the interaction. Support
rapid reversal and repeated presses without accumulating animation tasks.
Keep hit targets aligned with the visible control while it moves. Offer reduced
motion where the interface has substantial movement and stop effects when their
owner is removed or the state ends.

For character animation, inspect the rig type, joints, Animator/controller,
priority, asset permissions and load state. Verify the clip on the actual rig.
A placeholder pose, a successful load request or an asset ID alone does not
establish correct playback. Keep procedural fallbacks clearly identified and
verify their limits rather than presenting them as the original animation.

Use only asset-generation/import tools present in the connected catalog. Other
Roblox MCP servers may expose tools Luavexa does not have.

## Inspect the outcome

Exercise the control in the running client, then inspect the resulting client
and server state where relevant. Use `screenshot` for the 3D view; it is not a
guaranteed capture of every native editor panel. If the required surface is not
captured, use an available client/device capture or describe the unverified part.

Verify motion at normal and slowed playback when available. Test narrow screens,
reset/respawn, reopening a menu, disabled actions and text entry as applicable.
Compare the visual result with the user's requested direction before calling it
finished.
