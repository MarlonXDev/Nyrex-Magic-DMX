# Changelog

## [0.2.0] - 2026-12-15
- New: Simple Desk shows all 512 channels of a universe with a horizontal scroll bar, real faders and a jump to any channel
- New: Brackets with the fixture name above the desk channels that belong to a fixture
- New: Desk faders react to the mouse wheel, double-click and a right-click menu (full, half, zero, release)
- New: Update settings: when to look for updates, ask in a window, show only a small button, or install on close
- New: The update log after an update can be switched off
- New: Shortcuts F1 (handbook), Ctrl+, (settings), Ctrl+N, Ctrl+O and Ctrl+Shift+S
- New: Only one copy of the program can run at a time
- New: Tooltips on tabs, master controls, add buttons and outputs
- Changed: Menus and tabs share one row at the top, the program name is no longer shown twice
- Changed: Settings, handbook and About open as a window in the middle with a dark background and a close button
- Changed: Handbook rewritten in more detail with numbered chapters, search and jump to chapter
- Changed: Settings have a side navigation, Handbook and Settings are no longer tabs
- Changed: Fixture library actions are bundled in a Library menu
- Fix: The program could open twice after an update
- Fix: Chapters and settings pages could only be clicked on the text itself
- Fix: Arrows in output names and the import hint were shown as empty boxes
- Removed: Handbook and Settings tabs

## [0.1.2] - 2026-12-15
- Changed: New logo and file icon
- Fix: The license text in the setup no longer breaks lines in the middle of a sentence
- Fix: Arrow buttons for sorting chaser steps and effect fixtures were shown as empty boxes
- Fix: Channel names in the fixture editor were cut off

## [0.1.1] - 2026-12-15
- Changed: Setup is English only, without a language selection
- Changed: The license in the setup has to be scrolled to the end before it can be accepted
- Fix: Entries marked as changes were missing from the German update log

## [0.1.0] - 2026-12-15
- New: Desktop DMX control with fixtures, scenes, chasers, effects and collections
- New: Art-Net, E1.31 (sACN), OSC and loopback outputs, several outputs per universe, universes can be added and removed
- New: Art-Net, E1.31, OSC and loopback inputs with passthrough
- New: One-click Art-Net 127.0.0.1 setup for HNode and VRSL
- New: Virtual console with pages, buttons, faders, XY pads, color pickers, cue lists and labels
- New: Hotkeys for widgets and global actions, OSC and DMX learn for external control
- New: 26 effects for intensity, color and movement with live preview and BPM sync
- New: Simple desk, channel and fixture monitor, tap tempo, Grand Master and blackout
- New: Fixture library with generic and VRSL fixtures, QLC+ fixture library and .qxf import
- New: Import of QLC+ workspaces (.qxw) with a report of what was converted
- New: Own show format .nmdx with its own file icon
- New: Handbook in English and German, language switch, more languages through language files
- New: Errors & conflicts page with log, conflict check and GitHub issue report
- New: Automatic update check on start, update with automatic restart and update log
