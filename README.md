<p align="center">
  <img src="assets/branding/luavexa-hero.webp" alt="Luavexa Android" width="960" />
</p>

# Luavexa Android

Edit Roblox places, write Luau and test your work on Android.

[Leia em português](README.pt-BR.md) · [Download test builds](https://github.com/AxisWorker/Luavexa-android/actions/workflows/android.yml) · [Android guide](docs/ANDROID.md)

Luavexa is an independent, Android-first editor built with Rust, egui, wgpu and Luau. It builds on [rustudio](https://github.com/rippelz/rustudio) and [TouseefX's Android port](https://github.com/TouseefX/rustudio-android), with the Aurora interface and work focused on mobile performance, stability and touch usability.

The project is in early development. Roblox file support and the local runtime are available, with compatibility gaps that vary by experience. The current priority is making editing and Play reliable on Android. An integrated AI assistant is part of the roadmap.

## What you can work on

| Area | Available in the codebase |
| --- | --- |
| Scene editing | Explorer, Properties, object transforms, terrain, models and assets |
| Luau | Script editor, command bar and embedded Luau runtime |
| Local testing | Play and Run sessions with client/server simulation, physics, input and game interfaces |
| Files and projects | Roblox places and models in `.rbxl`, `.rbxlx`, `.rbxm` and `.rbxmx` formats, plus Rojo-style projects |
| Diagnostics | Output, profiling and optional GPU pass timing on supported hardware |
| External tools | An inherited MCP server for inspecting places, editing objects and scripts, and controlling tests |

These tools operate through Luavexa's own runtime. Some Roblox APIs and game behaviors remain incomplete. Check the [engine compatibility notes](docs/ENGINE-GAPS.md) when a place behaves differently from Roblox Studio.

## Install an Android test build

The app manifest requires Android 8.0 or newer. ARM64 is the primary phone target. Graphics compatibility and performance depend on the device and driver.

1. Open the [Luavexa Android workflow](https://github.com/AxisWorker/Luavexa-android/actions/workflows/android.yml).
2. Choose a successful run and check its branch and commit. Use a `main` build for merged code, or a specific PR build to test that change.
3. Download the `luavexa-arm64-release.apk` artifact. GitHub may require you to sign in to download it.
4. Extract the artifact archive and install the APK on your device.

Use the Release profile for performance testing. A successful build confirms compilation and packaging. Device testing establishes how that build runs.

### First launch and Play

The editor downloads Roblox Studio content from Roblox's CDN when it needs the built-in player scripts, character content, fonts, textures and sounds. Keep the app open with an internet connection and check Output for progress or errors.

Before that content is ready, Play can show a placeholder character without the expected camera, movement or animations. Wait for the content installation message, then stop and start Play again. The [Android guide](docs/ANDROID.md) covers setup and troubleshooting.

### Updates and existing projects

The app uses package ID `dev.luavexa.studio`. Older Rustudio APKs used `dev.rustudio.studio`, so the two apps have separate private data. Export or back up projects before changing installations. Check that the new app can open your files before removing the old one.

If Android rejects an update, check whether the APK uses a different signing key. The workflow can use a configured signing key or xbuild's built-in debug key. Uninstalling an app can remove its private data. Read the [migration guide](docs/LUAVEXA-0.1.1-DIAGNOSTICS.md) before proceeding.

## Current development

Work is concentrated on rendering cost, frame pacing, file import and Play stability.

- Texture and Decal rendering is being optimized for Low shading detail. GPU-specific paths need validation on each device and backend.
- Android Play setup and shutdown need testing across repeated sessions, including audio playback and device changes.
- The Aurora interface is being adapted for touch input and small screens.

Follow the [open pull requests](https://github.com/AxisWorker/Luavexa-android/pulls) for candidates under review and their test evidence. A fix in a PR becomes part of the default build after it is merged.

### MCP and the AI roadmap

The editor already includes an MCP server inherited from upstream. Its permissions cover reading, editing, Play, opening and saving places, and live Team Create writes. Review those permissions before connecting an external client.

Connected clients can use `list_skills` and `get_skill` to read the bundled [Luavexa development skill](skills/luavexa-mcp/SKILL.md). Its focused guides cover tools, construction, Luau, game interfaces, testing and compatibility. Guidance is loaded on demand through the existing Read permission; it does not execute an AI model or expand permissions.

The planned Luavexa assistant would use that foundation to inspect a project, consult Roblox and Luau references, propose changes and verify results. In-app model chat, skill routing and reference retrieval are still planned or experimental. Their presence in the roadmap does not establish availability in an APK.

## Build from source

Clone the repository and enter the workspace.

```sh
git clone https://github.com/AxisWorker/Luavexa-android.git
cd Luavexa-android
```

For Android, follow the [SDK, native tools and pinned xbuild setup](docs/ANDROID.md). With those prerequisites installed, build an ARM64 Release APK.

```sh
x build -p rustudio-android --platform android --arch arm64 --format apk --release
```

The local APK is written to `target/x/release/android/rustudio-android.apk`. Internal crate and binary names retain `rustudio` for compatibility with the existing build system. Desktop dependencies, the editor test harness and benchmark commands are documented in the [development guide](docs/DEVELOPING.md).

### Checks for contributors

Run the checks supported by your environment and report their actual results.

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

Inspect the [CI workflow](.github/workflows/ci.yml) for platform coverage. Android builds use the separate [APK workflow](.github/workflows/android.yml). Rendering, touch input, audio and Android lifecycle changes also need testing on a device.

## Report a problem or contribute

Include the build commit or PR, device model, Android version, GPU, graphics backend and steps to reproduce the issue. For rendering problems, include the quality settings and a repeatable camera view. Logs and screenshots help explain what happened.

Remove account credentials and private project content from anything you share. Roblox session cookies, MCP bearer tokens and API keys must stay private.

Read the [contributor engineering instructions](AGENTS.md) before editing. Useful contributions include reproducible compatibility reports, Android device testing, renderer fixes and touch usability improvements.

## Technical references

| Guide | Contents |
| --- | --- |
| [Android](docs/ANDROID.md) | Building, device behavior, graphics and troubleshooting |
| [Development](docs/DEVELOPING.md) | Workspace, command-line tools and verification |
| [Engine gaps](docs/ENGINE-GAPS.md) | Measured compatibility gaps and implementation notes |
| [Profiling](docs/PROFILING.md) | Captures and performance investigation |
| [Account access](docs/AUTH.md) | How account sessions are handled |
| [Aurora diagnostics](docs/LUAVEXA-0.1.1-DIAGNOSTICS.md) | App identity, logs and migration |

## Credits and license

Luavexa builds on the editor and engine developed by [rippelz and rustudio contributors](https://github.com/rippelz/rustudio), and the Android port by [TouseefX and contributors](https://github.com/TouseefX/rustudio-android).

The code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Third-party components retain their own licenses. See [credits and third-party notices](CREDITS.md), and the [Luavexa brand guide](docs/BRAND_GUIDE.md) for the existing artwork.

Luavexa is an independent community project. Roblox and Roblox Studio are trademarks of Roblox Corporation, which does not sponsor or endorse this project.

### Development skill references

- [MSayib / roblox-dev-skill](https://github.com/MSayib/roblox-dev-skill), [TabooHarmony / roblox-brain](https://github.com/TabooHarmony/roblox-brain), and [EL4CTEO / roblox-skills](https://github.com/EL4CTEO/roblox-skills): references for capability-aware workflows, testing and code review, adapted for Luavexa with [MIT notices](skills/luavexa-mcp/THIRD-PARTY-NOTICES.md).
- [brockmartin / roblox-game-skill](https://github.com/brockmartin/roblox-game-skill): consulted for development-workflow organization; its files are not bundled.
- [stoveez / PlazCode](https://github.com/stoveez/PlazCode) and SyphoDev: the supplied PlazCode archive helped identify third-party skill references and their separate licenses. PlazCode's proprietary components and SyphoDev's skill files/scripts are not redistributed here.
- [miqdadbadjuber / Anti Slop](https://github.com/miqdadbadjuber/anti-slop): development guidance used for documentation and interface review.

See the [skill source notes](skills/luavexa-mcp/references/sources.md) and [project credits](CREDITS.md) for attribution and the distinction between bundled guidance, consulted references and runtime components.
