AccessMesh - Step 8 Packaging (Scaffold)

Goal
- Make the Tauri desktop app packageable on macOS + Linux with explicit, user-visible behavior.

MVP packaging scope (scaffold)
- Configure Tauri bundling for macOS and Linux.
- Provide reproducible local build commands (dev + build).
- Ensure the app does not run silently in the background.

Files added/updated
- `apps/client-app/tauri.conf.json`: bundling targets + frontend build wiring.
- `apps/client-app/README.md`: local build/run instructions.

Verification steps when toolchain is available
- `cargo tauri dev` (dev mode)
- `cargo tauri build` (production bundle)

UI artifacts build cheatsheet
- macOS `.app`: `./build-mac-app.sh`
- Linux `.deb`: `./build-linux-deb.sh`
