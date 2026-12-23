# Changelog

## [0.8.0] - 2026-12-23
- New: Shared session: several PCs work on one show at the same time, over the internet with a link (Cloudflare tunnel, started from the program) or in the same network
- New: Password, waiting room and rights for guests: Watch, Operate, Edit or every right on its own; guests can be removed at any time, and everything that is transferred is encrypted
- New: Mouse pointers of the others with name and color, marks above the tabs, and a lock on whatever somebody is moving or typing in
- New: Blind mode: prepare changes while the output stays as it is, then apply them, also with a fade to the prepared look
- New: Backup PC in the same network: follows the show and takes over the output when the PC of the host fails
- New: Import from Unity: VRSL lights with address, position and direction, and the world as a model for the 3D stage; the model stays on your PC
- New: Automatic versions of the show with restore, and recovery after the program was not closed properly
- New: Change history with time, person and change; single changes can be taken back without losing the newer ones
- New: Undo and redo with Ctrl+Z and Ctrl+Y on every tab
- New: VRChat mode and a settings page Performance: in the background the program draws almost nothing while VRChat is running, DMX keeps its full rate
- New: Invert pan and Invert tilt for every light on the 3D stage
- Changed: The window only draws as often as needed, which saves a lot of computing power, also when nothing moves
- Changed: DMX output runs with higher priority and is not slowed down by Windows in the background
- Changed: MIDI, OSC and DMX inputs react at once instead of with the next picture
- Fix: The window redrew all the time because its title was set again in every picture

## [0.7.1] - 2026-12-15
- Fix: Typing a PIN or changing the port no longer breaks the web remote; the PIN applies without a restart, a port change waits until typing stops, and a busy port is tried again automatically
- New: Login screen for the web remote with PIN boxes, keypad and keyboard input, "Remember this device" and a short lock after 5 wrong tries
- New: Desk in the web remote: faders for every channel of every light, Full, Off and Release per light, quick colors, palettes, search and universe filter
- New: PC layout for the web remote with a sidebar, a status bar with BPM, Grand Master, BLACKOUT and STOP ALL, and keyboard shortcuts (Space GO, Shift+Space back, T tap, 1 to 5 views, F full screen)
- New: App icon and home screen support for the web remote
- Changed: GO starts the first cue list on the console when none has run yet

## [0.7.0] - 2026-12-15
- New: Audio track in the show: load a song or DJ set (MP3, WAV, FLAC, OGG, M4A), see its waveform under the tracks, move it with snapping, set volume and mute; the show stays in time with the song and jumps with it
- New: Chaser steps can wait for GO, so a chaser works as a cue list; the cue list widget has a large GO button, Back, Stop, a progress bar and shows the next cue
- New: GO and Back for the last used cue list as hotkeys (Ctrl+G, Ctrl+Shift+G)
- New: Palettes for color, position, beam and intensity, stored from the Simple Desk; scenes and console buttons use them and follow when a palette changes
- New: Palette pool at the bottom of the Simple Desk and palette buttons for the console
- New: Pixel map function: a grid of RGB lights with rainbow, gradient, wave, rings, plasma, moving bar, sparkle, rain, fire or a picture, BPM sync and live preview
- New: Web remote for phones and tablets in the same network: console pages, cue lists with GO, show transport and master controls in the browser, with QR code, optional PIN and Light, Dark and Midnight designs
- New: Settings page Web remote

## [0.6.0] - 2026-12-15
- New: 61 more languages, 63 in total: European languages from French, Spanish and Portuguese to Polish, Ukrainian, Greek and Icelandic, plus Turkish, Kazakh, Uzbek, Azerbaijani, Mongolian, Japanese, Chinese (Simplified and Traditional), Korean, Vietnamese, Indonesian, Malay, Filipino, Thai, Georgian, Armenian, Amharic, Swahili, Hausa, Zulu, Afrikaans, Arabic, Persian, Urdu and Hebrew
- New: Search in the language list by native name, English or German name or language code; Enter picks the first hit
- New: Fonts for Japanese, Chinese, Korean, Arabic, Hebrew, Thai, Georgian, Armenian and Ethiopic script are built in
- New: Arabic, Persian, Urdu and Hebrew text is shown right to left with joined letters
- Changed: The language list shows the English name next to every language

## [0.5.1] - 2026-12-15
- New: Protected stage files (.nmdxstage): a model is saved as encrypted shape and colors only, optionally with a password, so the stage can be shared without the FBX
- New: Test light and Center buttons for the selected light on the Stage tab
- New: Move the selected light with the arrow keys and Page Up / Page Down
- New: Light names in the 3D view, X/Y/Z arrows on the selected light and a direction cross in the corner
- New: Remember the camera view in the show
- Changed: The Stage panel is sorted into three steps with short explanations, the light list shows the current color of every light
- Changed: The first view shows the whole model and all lights
- Changed: A note appears when a model looks a hundred times too big or too small

## [0.5.0] - 2026-12-15
- New: Stage tab with a live 3D view of all lights: moving heads follow pan and tilt, colors, brightness, beams and light pools follow the output
- New: Load a 3D model of the venue or a VRChat world as FBX, glTF/GLB or OBJ; the lights light it up
- New: Place lights in 3D with position, rotation, hanging, beam angle and pan and tilt range, by numbers or with the mouse
- New: Stage window that can be moved to a second screen and switched to full screen (File menu, Shift+F9)
- New: XY pad with fan spread, saved positions as buttons, fine moves with Shift and release by double-click
- New: Speed dial widget for the global tempo with tap, half, double and fine steps
- New: Clock widget with time of day, stopwatch and countdown
- New: Frame widget that groups widgets and moves them along, also as a solo frame where only one button runs at a time
- New: F9 opens the Stage tab
- Changed: New console widgets are placed on a free spot of the page
- Changed: A new XY pad takes all moving heads of the show

## [0.4.2] - 2026-12-15
- New: Show clips can be dragged with the left mouse button onto other tracks
- New: Select several clips with a frame or Shift+click and move, duplicate or delete them together
- New: Cut clips at the playhead (Ctrl+K), copy and paste at the playhead, undo and redo in the show
- New: Fade handles on the clips, a snap line, and a preview of colors, levels and movement inside every clip
- New: Track headers with target track, eye, lock and renaming by double-click
- New: Keys on the Show tab for zoom, playhead steps and select all
- New: Errors are caught and the program keeps running; a crash report without personal data is saved and shown on the next start, ready for a GitHub issue
- Changed: The clip panel on the Show tab stays open and lists the keys when no clip is selected
- Changed: Error reports for GitHub leave out folders, user and computer names and network addresses
- Fix: Moving a clip on the Show tab only selected it

## [0.4.1] - 2026-12-15
- Changed: A new MIDI output takes the first MIDI device it finds
- Fix: A MIDI output without a device showed up as an error and filled the log with warnings; it now shows a hint on its card instead

## [0.4.0] - 2026-12-15
- New: Show tab with a timeline like a video editor: tracks, clips for scenes, chasers, effects and colors, fades, snapping, zoom, and shows of one to three hours and longer
- New: Effect gallery with a moving preview of every effect, filtered by movement, color and light
- New: 11 new effects: scanner, strobe burst, build-up, center out, odd / even, gradient wave, rainbow strobe, color center out, chaos, circle fan and swing
- New: 13 new ready-made effects in the gallery, among them Chaos, Swing, Ballyhoo and Crowd wave on the beat, Build-up over 16 beats and a pink / blue wave
- New: Own fixture file format .nmdxf (JSON text), saved from the fixture editor, opened by double-click and loaded from the fixture folder
- New: Icons for every channel type on the Simple Desk and in the fixture editor
- New: Overview on Inputs / Outputs with all universes, network adapters, MIDI devices, loopback lines and the state of physical controllers
- New: MIDI as input and output of a universe: control changes and notes on one MIDI channel become DMX channels 1 to 256
- New: Handbook links between chapters and to the tabs, a Back button, pictures, a legend of the channel icons and chapters for the show timeline, MIDI universes and the fixture format
- New: F8 opens the Show tab
- Changed: Handbook search finds sections that contain all typed words, marks them, counts the hits per chapter and jumps to the first one
- Changed: QLC+ import takes over MIDI inputs and outputs, switched off until a device is chosen

## [0.3.3] - 2026-12-15
- New: Effects turn their light on by themselves while they run, as long as nothing else sets brightness or color, so movements and chases are always visible
- New: Fixture folder can be opened from the Add fixtures window and the Library menu, .qxf files placed there are loaded with Reload
- Changed: Effect editor rebuilt: only fitting lights are listed and picked automatically when the effect type changes, tempo presets Slow, Normal and Fast, beat lengths as buttons, rarely used settings under More settings
- Fix: Movements on moving heads with the dimmer at 0 or no color ran invisibly
- Fix: Intensity effects on RGB lights with a dimmer stayed dark without a color
- Fix: Changing the effect type kept lights that cannot do the new effect

## [0.3.2] - 2026-12-15
- Changed: The last action wins: starting a scene, chaser or effect takes over its channels from presets and color pickers
- Changed: STOP ALL and Release all universes also release all presets
- Fix: After the Off preset, colors, effects and color presets stayed dark
- Fix: Preset buttons could stay lit after their values were released
- Fix: An error in the light engine no longer stops the output or closes the program

## [0.3.1] - 2026-12-15
- New: Shortcuts in the console edit mode: Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+D, Delete, arrow keys and Esc
- New: Undo and redo in the console edit mode with Ctrl+Z and Ctrl+Y, also as buttons
- New: Copied widgets can be pasted into another show
- New: The console page is moved with the right mouse button or the mouse wheel and goes on as far as needed, with a button back to the start
- New: Moving heads and lights of an effect can be ticked directly at its console button, also for all movement buttons of a page at once
- New: Simple Desk values can be typed after a double-click on the number
- New: Simple Desk values can be shown in percent or as 0–255
- Fix: The right mouse button no longer presses console buttons or moves faders

## [0.3.0] - 2026-12-15
- New: MIDI controller support: switch devices on under Settings > Controllers, teach pads and faders to console widgets, pads light up while their function runs
- New: Presets for the virtual console: ready-made rows for brightness, colors, positions, movements and effects, or a whole preset page, with a short explanation on first use
- New: Preset widget that sets a brightness, color or position for chosen fixtures with one click
- New: 18 new effects, among them Ballyhoo, tilt wave, pan and tilt sweep, spiral, cross, pendulum, flower, star, scissors, bounce, heartbeat, random strobe and color sparkle
- New: Effect templates with over 30 ready-made effects that use the fitting fixtures of the show
- New: Designs Light, Dark and Midnight under Settings > General
- New: Update bar at the top when a new version is out, optional quiet check every 15 minutes while the program runs
- New: 19 more hotkey actions (BPM, Grand Master, stop last, console pages, tabs, edit mode, full screen and more) and a button to add the standard hotkeys
- New: About page in the settings with author, license, links and the libraries used
- New: Favorites in the fixture library
- New: Monitor shows fixture categories, a legend for the channel types and a new List view
- Changed: Add fixture window is larger, manufacturers are grouped and closed until opened
- Changed: Simple Desk frames every fixture with name, channel range and a line where it ends
- Changed: Inputs and outputs page redesigned; network adapters are shown by name and addresses are hidden unless switched on
- Changed: Starting the program a second time brings the open window to the front, double-clicked show files open in it
- Fix: Buttons and fields were drawn light when Windows is set to light mode
- Fix: Menu entries under File and Help did not highlight on hover, and the open menu did not follow the mouse
- Fix: VRSL fixtures could show up twice in the fixture list
- Fix: Message "already running" after an update
- Removed: Network adapter list with addresses on the Inputs / Outputs page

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
