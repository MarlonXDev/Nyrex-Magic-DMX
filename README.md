<p align="center">
  <img src="assets/logo-512.png" alt="Nyrex Magic DMX" width="128">
</p>

<h1 align="center">Nyrex Magic DMX</h1>

<p align="center">
  Lighting control for live shows and VRChat events, right on your desktop.<br>
  DMX over Art-Net, sACN, OSC and MIDI. No hardware controller needed.<br>
  <a href="https://github.com/MarlonXDev/Nyrex-Magic-DMX/releases/latest">Download</a> · <a href="CHANGELOG.md">Changelog</a> · <a href="handbook/en.md">Handbook</a>
</p>

<p align="center">
  <img src="docs/screenshot-console.png" alt="The virtual console with color buttons, effects, faders, an XY pad, a cue list and a color picker" width="100%">
</p>

Nyrex Magic DMX lets you patch your lights, build scenes, chasers and effects, play the show live with mouse, keyboard, hotkeys or a MIDI controller on a virtual console, or plan a whole set on a timeline. It sends DMX to anything that speaks Art-Net, sACN, OSC or MIDI, from real nodes on your network to [HNode](https://github.com/Happyrobot33/HNode) for VRSL worlds on the same PC. If you know QLC+, it will feel familiar, and you can bring your QLC+ shows along.

## Download

Get `NyrexMagicDMX-Setup-x.y.z.exe` from the [Releases page](https://github.com/MarlonXDev/Nyrex-Magic-DMX/releases/latest) and run it. It installs for your user only, no admin rights needed, and adds a Start menu entry. Show files (`.nmdx`) open with a double-click. Windows 10 and 11, 64 bit.

Windows SmartScreen may warn because the setup is not code-signed: choose "More info", then "Run anyway". The release page also has `SHA256SUMS.txt` to check your download.

By default the program looks for a new version on every start and quietly every 15 minutes while it runs. A bar at the top shows a new version; one click installs it and the program restarts by itself. Unsaved changes are kept and reopened. In Settings, Updates you can check daily, weekly or never instead, show only a small update button, or download in the background and install when you close the program. After an update the log shows what is new, changed, fixed or removed.

## First steps

1. **Outputs.** Open Inputs / Outputs. Universe 1 already sends Art-Net to `127.0.0.1`, which reaches HNode or any other Art-Net receiver on this PC. For a node on your network, pick the network adapter and press Broadcast.
2. **Fixtures.** Open Fixtures and press + Add fixture. Choose a fixture, a mode, how many and the start address. Generic and VRSL fixtures are built in, the QLC+ fixture library on your PC is found automatically.
3. **Looks.** Open Functions and create a scene, a chaser or an effect, or pick one in the Effect gallery. ▶ Test shows your changes live on the lights.
4. **Play.** Open Virtual Console, press Edit, then Buttons for all functions. Press Done and click the buttons. Save with `Ctrl+S`.
5. **Plan.** Open Show, press + New show and drag colors, effects and scenes from the library onto the tracks. Space plays the show.

## What it can do

- **Fixtures.** Generic dimmers, RGB, RGBW, RGBA, RGBWAUV, moving heads, strobes, fog, VRSL movers and static lights, your own fixtures in the program's own `.nmdxf` format (plain JSON, easy to share) or as QLC+ `.qxf` files, and the whole QLC+ library on your PC, grouped by manufacturer with favorites. Every channel type has its own icon and can be changed per fixture.
- **Scenes, chasers, cue lists, collections.** Fades in and out, chaser steps with fade and hold in seconds or beats, loop, ping-pong, single shot and random order. Any step can wait for GO, so a chaser works as a theatre-style cue list with a big GO button, Back, a progress bar and the next cue marked (Ctrl+G).
- **Palettes.** Store colors, positions, beam settings and intensities from the desk as palettes. Scenes and console buttons use them, so changing a palette once changes every look that uses it.
- **Pixel mapping.** Place RGB lights on a grid and play rainbow, gradient, wave, rings, plasma, moving bar, sparkle, rain, fire or a picture over them, with BPM sync and a live preview.
- **55 effects and an effect gallery.** Ballyhoo, chaos, swing, circle fan, sweeps, waves, crossing beams, spiral, scanner, strobe bursts, a 16-beat build-up, chases, sparkle, fire, rainbow, gradient waves, police and more, with spread across fixtures, BPM sync and a live preview. The gallery shows 45+ ready-made effects with a moving preview and creates one with the fitting fixtures in one click. Effects turn their light on by themselves, so a movement never runs in the dark.
- **3D stage.** See your lights in 3D: moving heads turn live, colors and beams follow the output, and light pools show where every light points. Load your venue or VRChat world as FBX, glTF/GLB or OBJ and the lights light it up. To share a stage without handing out the FBX, turn it into an encrypted `.nmdxstage` file, optionally with a password. The view also opens as its own window for a second screen, with full screen.
- **Show timeline.** Plan a set of one, two or three hours like in a video editor: tracks with mute and lock, clips for scenes, chasers, effects and colors that you drag across time and tracks, fade handles, multi-select, cut, copy and paste, undo, snapping, zoom and scrubbing. Every clip shows a preview of its colors, levels or movement. Add the song as an audio track (MP3, WAV, FLAC, OGG, M4A) with its waveform, and the lights stay in time with the music. The show plays together with the live console.
- **Virtual console.** Pages with buttons (toggle, flash, blackout, tap, next step), faders (intensity, channel level, Grand Master, BPM, effect speed), XY pads for moving heads with fan and saved positions, speed dials, clocks and countdowns, frames and solo frames, color pickers and cue lists. Every widget can get a hotkey and can be learned to a MIDI pad or fader, an OSC message or a DMX input. Pages are endless: move around with the right mouse button. Edit mode has copy, paste, duplicate, undo and redo.
- **Presets.** Ready-made rows for brightness, colors, positions, movements and effects, or a complete preset page, built from the fixtures of your show. The last action wins, so presets and effects never block each other.
- **Shared session.** Several PCs work on one show at the same time. Start a session, send the link and the password, and let people in from the waiting room. Everyone sees the mouse pointers of the others with name and color, what somebody is moving is locked for the rest, and Ctrl+Z only takes back your own changes. Over the internet it uses a Cloudflare tunnel that the program starts for you, no port forwarding and no account; in the same network it works without. Rights from Watch to Edit, removing guests, end-to-end encryption with the password. Only the PC of the host sends DMX.
- **Blind mode.** Prepare changes and looks while the output stays exactly as it is, then apply them, on request with a fade.
- **Backup PC.** A second PC in the network follows the show and takes over the output within seconds if the main PC fails.
- **Versions and change history.** The show is saved in the background and earlier versions can be restored. The history shows who changed what, and every change can be taken back on its own.
- **Made for running next to VRChat.** VRChat mode switches on by itself: in the background the program draws almost nothing, while DMX keeps running at 44 Hz with higher priority.
- **Unity import.** An export script for Unity takes over the VRSL lights of your world with address, position and direction, and the world itself as a model for the 3D stage. The model stays on your PC, guests of a session only see the lights.
- **Web remote.** Control the program from a phone, tablet or another PC in the same network, in the browser, nothing to install: console pages, cue lists with GO, show transport, a desk with faders for every light and the palettes, Grand Master, BPM and blackout. QR code to connect, PIN login, sidebar and keyboard shortcuts on a PC, Light, Dark and Midnight designs.
- **MIDI controllers.** APC mini, Launchpad, X-Touch or any fader box: switch it on, teach the pads, and they light up while their function runs. A universe can also take MIDI in or send it out, like the MIDI plugin of QLC+.
- **Outputs and inputs.** Art-Net, E1.31 (sACN, unicast or multicast), OSC, MIDI and loopback, several outputs per universe, as many universes as you need. Inputs can be mixed into a universe. An overview shows every universe, network adapter, MIDI device and loopback line, and whether your controllers are ready.
- **Live tools.** Simple desk with all 512 faders of a universe, a frame and channel icons for every fixture, typed values in 0–255 or percent and a jump to any channel, a monitor with fixture categories, tap tempo, Grand Master, blackout and stop all.
- **QLC+ import.** Workspaces (`.qxw`) with universes, fixtures, scenes, chasers, sequences, EFX, RGB matrices, collections and the virtual console. A report shows what was converted and what was skipped.
- **Errors and conflicts.** One page lists problems that can stop a show from working, such as overlapping fixtures, universes without output or double hotkeys. One click opens a filled-in GitHub issue. If the program ever closes unexpectedly, the next start shows a crash report without any personal data, ready to post.
- **Your look and language.** Light, Dark and Midnight designs. 63 languages built in, among them English, German, French, Spanish, Portuguese, Italian, Russian, Ukrainian, Polish, Turkish, Greek, Japanese, Chinese, Korean, Arabic, Persian, Urdu and Hebrew, with a search field in the language list. More languages can be added as files.

<p align="center">
  <img src="docs/screenshot-stage.png" alt="The 3D stage with moving heads, washes and pars and their beams" width="100%">
</p>

<p align="center">
  <img src="docs/screenshot-session.png" alt="A shared session: two people edit the console, with their mouse pointers, names and colors" width="100%">
</p>

<p align="center">
  <img src="docs/screenshot-remote.png" alt="The web remote on a tablet and a phone: console page and cue list with GO" width="100%">
</p>

<p align="center">
  <img src="docs/screenshot-show.png" alt="The show timeline with color, movement and strobe tracks and the clip settings" width="100%">
</p>

<p align="center">
  <img src="docs/screenshot-effects.png" alt="The effect gallery with a moving preview of every effect" width="100%">
</p>

<p align="center">
  <img src="docs/screenshot-fixtures.png" alt="The fixture list with the channel editor, channel icons and the address map" width="100%">
</p>

## HNode and VRSL

HNode listens for Art-Net on port 6454. Nyrex Magic DMX sends Art-Net to `127.0.0.1` out of the box, so on the same PC it simply works: keep the Art-Net address `0.0.0.0` and port `6454` in HNode and choose the VRSL serializer. Universe 1 here is Art-Net universe 0, universe 2 is Art-Net universe 1, and so on. Keep the Art-Net input of Nyrex Magic DMX switched off on that PC, because usually only one program can listen on port 6454.

<p align="center">
  <img src="docs/screenshot-io.png" alt="The overview of all universes, network adapters, MIDI devices and controllers" width="100%">
</p>

## Keys and mouse

| Input | Action |
| --- | --- |
| Click a console button | Run or stop its function |
| Hold a flash button or its key | Function stays on while held |
| `Ctrl+B` | Blackout on or off |
| `Shift+Esc` | Stop all |
| `Ctrl+T` | Tap tempo |
| `Page Up` / `Page Down` | Previous or next console page |
| `F1` | Handbook |
| `Ctrl+,` | Settings |
| `Ctrl+N` / `Ctrl+O` | New show / open a show |
| `Ctrl+S` / `Ctrl+Shift+S` | Save / save as |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo your own changes, on every tab |
| `Ctrl+Backspace` | Stop the last started function |
| `Ctrl+G` / `Ctrl+Shift+G` | GO / back on the last used cue list |
| `Ctrl+1` … `Ctrl+5` | Console page 1 to 5 |
| `F2` … `F9` | Switch between the tabs |
| `Shift+F9` | Open or close the stage window (`F11` there: full screen) |
| `Space` / `Home` on the Show tab | Play or pause the show / back to the start |
| `Ctrl` + mouse wheel on the Show tab | Zoom the timeline |
| `Ctrl+K` on the Show tab | Cut at the playhead |
| `F11` | Full screen |
| `Ctrl+C` / `Ctrl+V` / `Ctrl+D` | Copy, paste, duplicate in the console edit mode |
| Mouse wheel on a desk fader | Change the value (`Shift` for steps of 10) |
| Double-click a desk fader | Release the channel |
| Right-click a desk fader | Full, half, zero or release |

Global hotkeys can be changed in File, Settings, Hotkeys. Widget hotkeys are set in the console's edit mode.

## Help

The handbook is part of the program (`F1` or Help, Handbook) and works offline, in English and German, with pictures, links between chapters, a legend of the channel icons and a search that marks every hit. It is also here as [handbook/en.md](handbook/en.md). A bug or a wish? File, Settings, Errors & conflicts has a button that opens a GitHub issue with the version, the conflicts and the last errors already filled in.

## Build from source

```
cargo build --release
cargo test
```

Needs a current stable Rust toolchain. The Windows setup is built with Inno Setup from `installer/setup.iss`. Every push to `main` builds and tests on GitHub Actions, and a new version in `Cargo.toml` publishes a release with the setup and `SHA256SUMS.txt`.

## Third-party software

Nyrex Magic DMX is written in Rust and uses [egui and eframe](https://github.com/emilk/egui), [serde](https://serde.rs), [roxmltree](https://github.com/RazrFalcon/roxmltree), [ureq](https://github.com/algesten/ureq) with [rustls](https://github.com/rustls/rustls), [tungstenite](https://github.com/snapview/tungstenite-rs), [spake2](https://github.com/RustCrypto/PAKEs) and [chacha20poly1305](https://github.com/RustCrypto/AEADs) for shared sessions, [midir](https://github.com/Boddlnagg/midir), [sha2](https://github.com/RustCrypto/hashes), [socket2](https://github.com/rust-lang/socket2), [if-addrs](https://github.com/messense/if-addrs), [rfd](https://github.com/PolyMeilex/rfd), [image](https://github.com/image-rs/image), [dirs](https://github.com/dirs-dev/dirs-rs) and [open](https://github.com/Byron/open-rs), all under MIT or Apache-2.0. For internet sessions the program downloads [cloudflared](https://github.com/cloudflare/cloudflared) (Apache-2.0) from Cloudflare when you agree to it; it is not part of the setup. QLC+ is a separate project by its own authors; Nyrex Magic DMX only reads its file formats. Art-Net™ is a trademark of Artistic Licence.

## License

MIT © NyrexFur (MarlonXDev). See [LICENSE](LICENSE).
