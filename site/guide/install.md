# Install

Keyternity runs on Windows, macOS and Linux. Downloads are on the
[releases page](https://github.com/inviti8/keyternity/releases/latest).

## Windows

1. Download `Keyternity-<version>-windows.msi`.
2. Open it and approve the Windows prompt. Keyternity installs to
   `Program Files\Keyternity` and appears in the Start menu.

To update, install the newer `.msi`. It replaces the installed version.

If you would rather not install, download `Keyternity-<version>-windows.zip`,
extract it anywhere, and run `Keyternity.exe`.

::: tip "Unknown publisher"
The installer isn't code-signed yet, so Windows may show a SmartScreen notice
that the publisher is unknown. Choose **More info**, then **Run anyway**.
:::

::: warning Upgrading from 0.10.0 or older
Versions up to 0.10.0 used a different installer (`…-windows-setup.exe`).
Uninstall that version from Windows Settings before installing the `.msi`,
or you will have two copies.
:::

## macOS

1. Download `Keyternity-<version>-macos-arm64.dmg` (Apple silicon).
2. Open it and drag **Keyternity** to **Applications**.

The app isn't notarized. The first time, right-click it and choose **Open**.

Video export uses your system's FFmpeg. Install it with `brew install ffmpeg`.

## Linux

1. Download `Keyternity-<version>-linux-x86_64.zip` and extract it.
2. Run `Keyternity` from the extracted folder.

Keyternity needs GTK 3, GLib 2 and ALSA, which most desktops already have.
Video export uses your system's `ffmpeg`, from your package manager.

## Updates

Keyternity doesn't update itself. To see whether a newer version is out, choose
**Check for Update** on the startup window. It opens the download page if there is one.

## Where Keyternity keeps its files

Settings, the autosave, recent files and the crash log are kept in your user
data folder, not in the install folder. On Windows that is
`%APPDATA%\keyternity\keyternity\data`. **Help › Config Folder** opens it.

Optional tools are downloaded there the first time you use them: FFmpeg for
video export (Windows), whisper.cpp for transcription, and the voice models.
Each download is checked against its publisher's checksum before it is used.

## Next

Follow the [Starter guide](/guide/starter-guide) to make your first rig.
