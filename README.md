**English · [Deutsch](README.de.md)** · [Original README and interface](README.legacy.md)

<p align="center">
  <img src="desktop/assets/oopsieveil.svg" width="84" height="84" alt="">
</p>

# OopsieVeil

OopsieVeil is a Windows app for showing selected data during a demo. Pick a window or a local text file, then choose how to replace email addresses, passwords, IPv4 and IPv6 addresses, wallets, MAC addresses and UUIDs. The app builds a separate view of the fields it recognizes.

> [!IMPORTANT]
> **Share only OopsieVeil Share · Live.** Your original app stays unchanged. Screenshots of that app, direct window sharing and full-desktop recordings can still show the original values. Check the recipient's view with invented data first.

[Build on Windows](#build-on-windows) · [Try Notepad](#try-notepad) · [Choose replacements](#choose-replacements) · [Browser demo](demos/index.html)

![The Editor profile with all seven categories enabled and a separate mode button for each](docs/media/editor-source.png)

## Windows preview

Get the [Windows x64 preview](https://github.com/levox00/OopsieVeil/releases/tag/v0.1.0-preview.1). Pick the per-user installer or extract the entire portable ZIP and open `oopsieveil.exe`. Both downloads are unsigned. The release includes SHA-256 checksums. Close the standalone Lab and use **Settings → Quit app** before updating or uninstalling.

Click the sliders at the top of the app picker to open **Settings**.

![Settings with a loaded DLL and the option to quit the whole app](docs/media/settings.png)

| Setting | Behavior |
| --- | --- |
| **Start with Windows** | Preselected on a new installation. Uncheck it in setup or change it in Settings. The portable ZIP does not register itself. Disable startup before moving a portable copy. |
| **Start minimized** | At sign-in, minimize to the taskbar. Opening the app manually brings the main window back. No source reconnects automatically. |
| **Keep running on close** | On by default. If a DLL is loaded, closing the main window keeps the current user process and any active Share window running. There is no tray icon or system service. Launch OopsieVeil again to reopen the controls. With no DLL loaded, closing exits. |
| **Auto-save settings** | On by default. Profile changes persist automatically. Turn it off to try temporary changes. Re-enabling it saves the current profile changes, including public aliases. App-level switches are always remembered. |
| **Runtime DLL** | Turn off to disconnect the source and release the main app’s runtime. Turn on to reload it for enabled, linked profiles. Other programs, including the standalone Lab, manage their own DLLs. |

**Quit app** stops the process and all its windows. The uninstaller leaves profiles in the local settings directory.

## Build on Windows

Use Rust for Windows x64 MSVC, Visual Studio C++ Build Tools and the Windows SDK. The first desktop build needs access to GitHub and crates.io. The [desktop workspace](desktop/Cargo.toml) pins [Rune to a specific revision](docs/RUNE_PIN.md). The root workspace uses local crates.

Run these commands in PowerShell from the repository root.

```powershell
cargo build --locked -p veil-runtime --target-dir target
cargo build --locked --manifest-path desktop/Cargo.toml --target-dir target
.\target\debug\oopsieveil.exe
```

Keep `oopsieveil.exe`, `veil-dummy.exe` and `veil_runtime.dll` together in the same trusted build directory. If the DLL does not load, check that both builds used the same target directory. The Windows UI and CLI use English. Windows supplies localized app names and system dialogs.

## Try Notepad

1. Open [Notepad.txt](demos/Notepad.txt) in Notepad and save a local copy. Use the sample values.
2. In OopsieVeil, search for **Notepad** or **Editor**, turn on the profile and click **…**. Use **Other window** if the program is missing. **No source** means the rules are ready but nothing is connected.
3. Choose **Watch file** or drop the copy on the source buttons. Change the sample email and save. In **Random** mode, look for a new alias in **OopsieVeil Share · Live**. The profile itself continues to show examples.
4. To test unsaved changes, click **Stop**, then **Pick window**. Choose the correct window in the [Windows picker](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture). The profile name does not restrict your selection. Use large text for the first test.
5. Check the output below before starting a call. Closing the live view, stopping the source or changing the active rules disconnects it. A restart also leaves sources disconnected.

![Share view showing seven replacement values read from the sample file](docs/media/live-output.png)

### What the audience sees

The live view contains up to 64 distinct recognized fields. It omits the window image, title, file path and surrounding text. [Windows OCR](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine) can miss or misread values. Protected windows and missing OCR languages may prevent recognition. **Watch file** accepts local UTF-8 files up to 256 KiB with a `.txt`, `.md`, `.csv` or `.log` extension.

If you turn off a category and select **Allow originals**, its original values may appear in orange. A line with a password hint produces at most a synthetic password example. The app does not read protected password controls. An unlabeled secret might resemble a different field. Never use real credentials for testing.

### Antigravity and screenshots

For the Antigravity app, [Google documents an account setting](https://antigravity.google/docs/settings/) called **Hide name and email**. Open global settings with **Ctrl + ,** and search for that name. If available, it can hide your name, email and profile photo on the greeting, settings and feedback screens. OopsieVeil shows a reminder in the profile. It does not change or verify that setting. Check a fresh screenshot before sharing. Addresses in documents and existing screenshots can still be visible.

## Choose replacements

Open **…** on a profile. In the **Email** row, click **Random ›** or the current mode. The switch beside it controls whether to replace that category. Keep it on to hide the original. Check **Sample output**. Go back or press **Esc** to apply a valid edit automatically.

| Mode | Output |
| --- | --- |
| **Random** | The default. A recognized value keeps the same generated alias for the current connection. |
| **Custom** | A public alias you supply. Password and wallet aliases accept 1–20 ASCII letters, digits or hyphens and get a demo marker. Other aliases allow up to 32 characters and 127 UTF-8 bytes. |
| **Placeholder** | A fixed label such as `[EMAIL REDACTED]`. |

![Custom email replacement with a sample output of Sky](docs/media/replacement-mode.png)

**Apply to all fields in this app** sets Random or Placeholder for all seven categories and removes existing custom aliases for that profile. The switches stay as they were. **Discard** keeps the previous value. Invalid entries are discarded when leaving the editor. Reconnect after changing the active profile.

## Manage profiles

- Every app starts **off**, including the Lab and games. Click the icon, name, card or switch to enable one profile. All seven categories start selected. Turning a profile off and on preserves your choices.
- **Search apps** filters the Windows catalog. **Customized** shows edited profiles. The picker starts with two columns and adapts from one to four. Refresh rescans the catalog. Portable programs may be missing. A letter stands in for an unavailable icon.
- **What to replace → Replace all** selects every category without changing the app switch or replacement modes. **Esc** goes back or clears the search.
- **Game?** is an estimate based on names, Windows identifiers and [shortcut targets](https://learn.microsoft.com/en-us/windows/win32/properties/props-system-link-targetparsingpath). **Enable all** skips potential games unless you choose **Include possible games**. **Disable all** includes games.
- **Bulk actions** (**Manage** in a narrow window) applies to the whole loaded catalog, even during a search. Under **DLL links**, choose **All**, **Enabled** or **Disabled**, then **Remove links** or **Restore links**.
- **Remove DLL link** stops using the runtime for that profile and keeps its settings. **Restore DLL link** restores the association without enabling a disabled app. The shared DLL remains on disk. OopsieVeil loads it in its own process. Enabling a profile does not start a program or capture a window.

### Local settings

The main app stores settings under `%LOCALAPPDATA%\OopsieVeil\` using hashed profile identifiers.

| File | Contents |
| --- | --- |
| `settings-v1.json` | Auto-save, minimize on sign-in, close behavior and runtime preference. Windows manages the login entry separately. |
| `apps-v2.json` | Activation, DLL associations and category switches. On first migration only the field choices carry over from `apps-v1.json`. The old file remains intact. |
| `modes-v1.json` | Modes and **plain-text custom aliases**. Use invented values. The app does not write captured originals to this file. |

## Test without connecting a source

Enable **OopsieVeil Lab** and open **…**. **Share view** shows seven examples in **OopsieVeil Share**. Share only that window for this test.

**Local view** shows editable inputs only when Windows confirms [capture exclusion](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity) for supported capture paths. Otherwise it shows the share output and locks editing. The password stays synthetic. Use **Apply to share**, then **Confirm originals** if exceptions are enabled. Changing Lab rules returns the output to samples. **Reset samples** also clears local edits.

| Other entry points | How to try them |
| --- | --- |
| [Browser demo](demos/index.html) | Download the repo and open `demos/index.html` locally. Switch between **English** and **Deutsch** at the top. The offline demo runs its own JavaScript rules and keeps the original visible on the left. |
| [Standalone Lab](docs/DUMMY.md) | Enable the Lab profile in the main app. Run `target/debug/veil-dummy.exe` and choose **Load DLL**. Use **Shuffle** for new random values or **Unload DLL** to stop. Standalone aliases and modes last for the session. |
| [Rust CLI](crates/cli/src/main.rs) | Run the built-in example below to see how values split across input chunks are handled. The command accepts only built-in sample data. |

## Rendering and tests

The app uses Rune and native WebGPU through `wgpu` on DirectX 12. A [WGSL shader](desktop/src/veil.wgsl) draws the header waves. [Shared visuals](desktop/src/visual.rs) provide the palette, icons and fallback gradient. The top-right control pauses animation for the session. Reduced motion starts with a still background. The share and local views stay still.

After building both Windows targets, run these checks from the repository root.

```powershell
cargo run --locked --offline -- demo
cargo test --locked --workspace
cargo test --locked --manifest-path desktop/Cargo.toml --target-dir target
.\target\debug\oopsieveil.exe --self-test
.\target\debug\veil-dummy.exe --self-test
.\target\debug\oopsieveil.exe --ocr-self-test docs/media/live-output.png email
```

The executable checks run without windows and return exit code `0` on success. The OCR check uses the example image and tests all three email modes. It does not capture your desktop. These checks do not verify a real meeting or recording.

The CLI preview buffers unfinished words. It replaces invalid UTF-8 and words over 320 bytes in full. Detection can hide harmless values or miss addresses in URLs. Wallet detection checks the 40-hex-digit EVM address format without verifying a checksum.

## Technical notes in German

[Lab and DLL contract](docs/DUMMY.md) · [Architecture](docs/ARCHITECTURE.md) · [Threat model](docs/THREAT_MODEL.md) · [Supported surfaces](docs/SUPPORT_MATRIX.md) · [Project plan](docs/PLAN.md)
