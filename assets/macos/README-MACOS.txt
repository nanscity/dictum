Modified by Nandu Krishnan, 2026-12-14, English localisation.
How to install and open Dictor on macOS
=======================================

Step 1. Drag Dictor.app to Applications
---------------------------------------
Drag the Dictor.app icon onto the Applications shortcut in this window.
Do not run the app directly from the .dmg disk image.


Step 2. If macOS blocks the first launch (Gatekeeper)
-----------------------------------------------------
This is a free open-source project built without a paid Apple Developer ID
certificate or Apple notarization. When downloaded via a browser (Safari,
Vivaldi, Chrome), macOS adds a quarantine attribute and may show a warning on
first launch: "Dictor.app cannot be opened…" or "Apple could not verify…".

Note: Starting with macOS 15 Sequoia, the old "Right-Click -> Open" workaround
no longer works for unsigned apps — use either method below:

Option A — GUI (via System Settings):
  1. Try opening Dictor.app from Applications and click "Done" / "OK"
     on the warning dialog.
  2. Open: System Settings -> Privacy & Security.
  3. Scroll down to the Security section — next to the notice about Dictor.app,
     an "Open Anyway" button will appear. Click it and confirm with your
     password / Touch ID.

Option B — One Terminal command (fastest):
  1. Open Terminal (press Cmd + Space and type Terminal).
  2. Run the following command to clear the browser quarantine flag:

     xattr -dr com.apple.quarantine /Applications/Dictor.app

  3. Then open Dictor.app normally from Applications.


Step 3. Grant permissions for dictation
---------------------------------------
After the first launch, allow access to:
  - Microphone (for speech recognition);
  - Accessibility (for the Option + Command hotkey and Cmd + V paste).
