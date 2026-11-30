# Maps and scene construction

Inspect the existing world, spawn, scale, collision rules and movement settings.
For an extension, identify the model or folder that owns the requested feature.
For a new scene, establish the intended route and the player's actions before
creating detail. Use the user's genre and visual direction rather than a fixed
template or a mandatory framework.

## Build a playable structure

Keep related geometry under a named model. Distinguish static anchored surfaces
from moving or simulated parts deliberately. Check collision, transparency and
placement properties on the created instances; appearance alone does not establish
collision or a safe spawn.

Make the route understandable from the actual player camera. Check landing room,
ceiling clearance, ramps, corners, boundaries and return paths using the project's
real character size and movement. Do not assume a jump or passage works because
it looks short in the editor camera. Include recovery from falls where the game
requires it.

Prefer reusable models and coherent materials to thousands of unrelated parts.
Use bounded batches for a large build. A Luau loop that creates a scene should
have finite work and yield where needed; a timeout can leave a partially built
scene. Give the generated group a clear identity and inspect it before retrying
so it is not duplicated.

For file-based construction, read the project's existing Rojo/Argon mapping.
Review an `apply_project` dry run before applying it. Leave `delete_extra` off
unless removing the identified extra instances is intended and authorized.

## Add presentation to the structure

Choose lighting, materials and silhouettes for navigation and the requested
identity. Keep the main route and interactable objects readable on a phone.
Imported models need inspection for embedded scripts, excessive geometry and
unavailable assets before they become part of the running game.

Luavexa's asset and API coverage can differ from Roblox Studio. Verify a model's
mesh, textures, sounds and animation in the actual target runtime. A file that
imports successfully may still contain assets the device cannot load.

## Check the map through play

Use a normal player test for spawn, camera, movement, interactions and traversal.
Use server diagnostics for authoritative triggers and client observations for
the camera/UI. Check both intended routes and attempts to bypass the challenge.

Capture a player-height view and inspect logs. A free-camera screenshot is useful
for composition but cannot certify traversal. When phone performance matters,
compare the same scene, camera, quality and resolution. Record measured results
and remaining device checks instead of promising a frame rate from part count.
