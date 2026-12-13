# Support

How to get help, report a problem, or suggest something.

## Contact

![The Feedback window](/img/feedback-window.png)

Email **[support@heavymeta.art](mailto:support@heavymeta.art)**.

It helps to include:

- your Keyternity version (shown on the startup window) and operating system
- what you were doing, and what happened instead of what you expected
- the rig file, if you can share it
- the crash log, if the app crashed (see below)

You can also write from inside the app: **Feedback** in the top bar opens a
window where you type your message, then **Email support** opens it in your
mail program.

## Bugs and feature requests

Bug reports and ideas are also welcome as
[issues on GitHub](https://github.com/inviti8/keyternity/issues). In the app,
**Feedback › Open as GitHub issue** starts one with your text.

## If Keyternity crashed

The next time you start Keyternity after a crash, it tells you so, shows where
the crash log is, and offers to open it. Attach that file to your email.

The log is `crash.log` in Keyternity's data folder
(`%APPDATA%\keyternity\keyternity\data` on Windows). **Help › Config Folder**
opens the folder.

## Recovering work

Keyternity keeps an automatic backup of the rig you are working on. After a
crash, look for the backup on the startup window, marked
*Auto-generated backup file*, and open it.

## Common problems

**Windows says the installer is from an unknown publisher.** The installer isn't
code-signed yet. Choose **More info**, then **Run anyway**. See [Install](/guide/install).

**Video export fails.** Keyternity needs FFmpeg for MP4 and GIF. See
[Exporting](/export/export).

**A file won't open.** Keyternity opens `.skf` and `.skfe` rigs, Photoshop
`.psd` files, and DragonBones `_ske.json` rigs with their `_tex.json` and
`_tex.png`. See [Photoshop import](/rigging/psd-import) and
[DragonBones](/export/dragonbones).
