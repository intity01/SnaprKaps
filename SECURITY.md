# Security policy

## Supported versions

Only the latest release and the `main` branch receive security fixes.

## Reporting a vulnerability

Please do **not** open a public issue for security problems.

Use GitHub's private vulnerability reporting instead: open the repository's **Security** tab and
choose **Report a vulnerability**. Include the SnaprKaps version, your Windows build, steps to
reproduce and what an attacker could gain.

You can expect a first reply within 7 days. Once a fix is released we credit the reporter unless
you ask us not to.

## What SnaprKaps does with your screen

SnaprKaps never sends data over the network and has no telemetry.

- **Captures** stay in memory and on the clipboard. They are written to disk when you save them, or
  when you turn on auto-save.
- **Recordings** start and stop when you say so, and are written to your clips folder. They can
  include the computer's sound (on by default) and your microphone (off by default).
- **Keys**: a shortcut box in Settings reads the keyboard while it waits for a key. If you let
  SnaprKaps replace the Windows capture keys (off by default), it watches for those keys while it
  runs. No other key is kept.
- **The log** in `%LOCALAPPDATA%\SnaprKaps\logs` holds starts, exits, warnings, errors, crashes
  and one line per finished recording (format, size, length). It can name a file or folder, holds no
  images, and stays on your PC.
