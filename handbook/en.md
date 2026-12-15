# Nyrex Magic DMX Handbook

Nyrex Magic DMX controls lights over DMX from your desktop. You build a show from fixtures, scenes, chasers and effects, and play it with mouse, keyboard and hotkeys on the virtual console. No hardware controller is needed. Shows are saved as `.nmdx` files.

## Quick start

1. Open **Inputs / Outputs**. Universe 1 already sends **Art-Net to 127.0.0.1**, which reaches HNode or any other Art-Net receiver on this PC.
2. Open **Fixtures** and click **+ Add fixture**. Pick a fixture, a mode, how many, and the start address.
3. Open **Functions** and create a **Scene**. Tick the fixtures, set the channel values and press **▶ Test** to see it live.
4. Open **Virtual Console**, click **Edit** and then **Buttons for all functions**. Click **Done**.
5. Click the buttons to play your show. Save with **Ctrl+S**.

## The main window

- **Menu bar:** File (new, open, save, QLC+ import) and Help (handbook, errors & conflicts, updates, about).
- **Tab bar:** the work areas of the program.
- **Master strip:** BPM with **TAP** and beat LED, the **Grand Master** fader, the number of **active** functions, **BLACKOUT** and **STOP ALL**.
- **Status bar:** how many outputs are active, packets sent, engine rate, and a red or yellow counter when there are errors or conflicts. Click the counter to open them.
- A **?** marker explains the area next to it. Hover over it or over any control to see a tooltip.

## Universes, inputs and outputs

A universe is 512 DMX channels. A new show has four universes; add more with **+ Universe** or remove the selected one with **− Universe** (only when it has no fixtures).

Each universe can have **several outputs** at the same time, for example Art-Net to HNode and sACN to a real node.

### Art-Net

- **Network adapter:** the adapter the packets leave from. `127.0.0.1` means this PC only.
- **Target address:** where the packets go. Use `127.0.0.1` for programs on this PC, the **Broadcast** button for all nodes on that network, or the IP of one node.
- **Art-Net universe:** the universe number on the wire. Universe 1 in the show is Art-Net universe 0 by default, like in QLC+.
- **Port:** 6454 is the Art-Net standard.

### HNode and VRSL

HNode listens for Art-Net on port 6454 on all adapters. To feed it from this PC:

1. In **Inputs / Outputs** select Universe 1 and press **Use Art-Net 127.0.0.1 for this universe**.
2. In HNode keep the Art-Net address `0.0.0.0` and port `6454`, serializer **VRSL**.
3. More universes: give Universe 2 Art-Net universe 1, Universe 3 Art-Net universe 2, and so on.

Keep the **Art-Net input** of this program switched off on the HNode PC. Usually only one program can listen on port 6454, and HNode needs it. The program warns you in **Errors & conflicts** if both are on.

### E1.31 (sACN)

Choose **Multicast** for the standard multicast address, or switch it off and enter a target IP. sACN universes start at 1. Priority 100 is the default; a higher value wins on receivers that merge sources.

### OSC

Sends every changed channel as an OSC float (0.0–1.0). The default path `/{u}/dmx/{c}` and port 9000 + universe match QLC+. `{U}` and `{C}` count from 1 instead of 0.

### Loopback

A loopback output copies a universe to a loopback line. Another universe can use that line as its **input**. This is useful to route one universe into another.

### Inputs

An input receives DMX (Art-Net, sACN, OSC or loopback). With **Passthrough** the received values are mixed into the universe (highest value wins). Input channels can also be learned on virtual console widgets.

## Fixtures

**+ Add fixture** opens the library:

- **Generic** fixtures: dimmer, RGB, RGBW, RGBA, RGBWAUV, moving heads, strobe, fog, and generic 2–32 channel devices.
- **VRSL** fixtures for VRChat worlds.
- **★ your own** fixtures imported from `.qxf` files (File → Import QLC+ fixture).
- **QLC+** fixtures: if QLC+ is installed, its whole fixture library and your QLC+ user fixtures are found automatically.

Set the amount, universe and start address. **Next free** finds a free address. **Gap between** leaves empty channels between fixtures.

Click a fixture in the list to edit it. You can rename it, move it, and change the **type** of each channel. The type matters: dimmer and color channels mix by the highest value (HTP) and follow the Grand Master; all other channels take the newest value (LTP). Effects use the types to find colors, dimmers, pan and tilt.

**Highlight** sets a fixture to full so you can find it. The **address map** at the bottom shows which channels are used.

## Functions

### Scenes

A scene is a set of channel values. Only **ticked** channels belong to the scene. Use the color button on RGB fixtures, the capability list on fixtures from QLC+, **Capture current output** to copy the current look (for example from the Simple Desk), and **▶ Test** to see changes live. **Fade in** and **fade out** soften starting and stopping.

### Chasers

A chaser plays scenes step by step. Each step has a **fade** (blend into the step) and a **hold** (time it stays). With **Time in beats** both are counted in beats of the global BPM. Order: loop, ping-pong, single shot or random. A step with fade 0 and hold 0 waits until you press **Next** (Cue list or a Next button).

### Effects

Effects generate values live. Pick the fixtures in the order the effect should run across them.

- **Intensity:** pulse, saw, ramp down, blink, strobe, chase, bounce chase, flicker, sparkle, fire, lightning, breathe.
- **Color:** rainbow, color fade, color chase, police, color strobe, random colors.
- **Movement:** circle, figure eight, horizontal and vertical line, square, diamond, fan, random movement.

**Speed** is in cycles per second, or switch on **Follow BPM** and set beats per cycle. **Spread** shifts the fixtures against each other (0 = together, 1 = evenly across one cycle). **Width** sets how long a light stays on. Movement effects use **size** and **center**. Color effects open the dimmer by default so the colors are visible. The preview shows the result before it reaches the lights.

### Collections

A collection starts and stops several functions together.

## Virtual Console

The virtual console is where you play the show. It can have several pages.

Click **Edit** to change it:

- **Add** buttons, faders, XY pads, color pickers, cue lists and labels.
- **Drag** a widget to move it, drag the **corner** to resize. Everything snaps to the grid.
- The panel on the right sets caption, color, action, function, hotkey and external control.
- **Buttons for all functions** creates a button for every function that has none yet.

Widgets:

- **Button:** toggle a function, flash it while held, blackout, stop all, tap tempo, next or previous chaser step.
- **Fader:** function intensity, channel level, Grand Master, BPM, or effect speed.
- **XY pad:** pan and tilt for the selected moving heads.
- **Color picker:** sets the color of the selected RGB fixtures. **Off** releases them.
- **Cue list:** shows the steps of a chaser; click a step to jump, use ◀ ▶ ■.
- **Label:** a title or note.

Running functions are marked with an orange border.

## Hotkeys

- In edit mode select a widget, click the hotkey button and press the key (Ctrl, Shift and Alt combinations work). **Esc** cancels, **Delete** removes it.
- Flash buttons stay on while the key is held.
- Global hotkeys (Blackout, Stop all, Tap, page up/down, Grand Master up/down) are in **Settings → Hotkeys**. Defaults: Ctrl+B blackout, Shift+Esc stop all, Ctrl+T tap, Page Up/Down change console page.
- Double-used keys are listed in **Errors & conflicts**.

## External control

In edit mode click the **External control** button of a widget, then move a control on your OSC app or on a DMX input. The widget learns it.

- **OSC:** switch on **OSC control input** in **Settings → General** (port 7701 by default).
- **DMX:** set an input on a universe in **Inputs / Outputs**.

Buttons react above half, faders follow the value.

## Simple Desk

The Simple Desk shows raw faders for every channel of a universe. Drag a fader or use the mouse wheel (Shift = steps of 10). Touched channels override everything and glow orange. Double-click a fader to release it, or use the release buttons.

## Monitor

**Channels** shows all 512 values of a universe; fixture starts are marked. **Fixtures** shows each fixture with its current color, brightness and position.

## Tempo, Grand Master and Blackout

- **TAP** in the master strip (or Ctrl+T) sets the BPM from your taps. Effects with **Follow BPM** and chasers in beats follow it.
- The **Grand Master** scales all dimmer and color channels.
- **BLACKOUT** sets all dimmer and color channels to zero until you switch it off.
- **STOP ALL** stops every running function.

## Importing from QLC+

**File → Import QLC+ workspace (.qxw)** converts a QLC+ show:

- universes with Art-Net, E1.31, OSC and loopback outputs and inputs
- fixtures (with the real channel layout if the fixture definition is found on this PC)
- scenes, chasers, sequences, EFX (as movement effects), RGB matrices (as the closest color effect) and collections
- virtual console buttons, faders, cue lists, XY pads, labels and their keys

After the import a report lists what was converted and what was skipped (for example shows, audio, scripts or USB DMX outputs). An imported Art-Net input is switched off so it does not take port 6454 from HNode. Save the result as `.nmdx`.

## Errors and conflicts

**Settings → Errors & conflicts** lists problems that can stop something from working: overlapping fixtures, universes without output, two universes sending to the same target, double hotkeys, buttons without a function, network errors and more.

- **Copy report** copies a summary to the clipboard.
- **Report on GitHub** opens a new issue with the report filled in. Add what happened and submit it there.
- **Open log folder** shows the log file.

## Updates

The program checks GitHub for a new version on every start. When one is found, a window asks you to update. **Update now** downloads the setup, checks it and installs it; the program then **restarts by itself**. Unsaved work is kept and reopened. After the restart the **update log** shows what is new, changed, fixed or removed.

You can switch off the check and look at the full update log in **Settings → Updates**.

## Languages

English and German are built in. Switch in **Settings → General → Language**. To add a language, press **Create language template**, save the template as `xx.json` (for example `fr.json`) in the same folder, set `_code` and `_name`, translate the texts and restart. A `handbook.xx.md` next to it translates this handbook.

## Files and folders

- Shows: `.nmdx` files, saved wherever you like. Double-click opens them in the program.
- Settings, logs, your fixtures and extra languages: **Settings → General → Open data folder**.

## Troubleshooting

- **HNode gets nothing:** check that Universe 1 has an active Art-Net output to `127.0.0.1`, that the status bar counts packets, and that the Art-Net input of this program is off.
- **A color effect stays dark:** the fixture needs red/green/blue channels with the right type; check **Open dimmer**.
- **Moving heads don't move:** the fixture needs pan and tilt channels with the right type.
- **A hotkey does nothing:** click into the console area first; hotkeys are paused while you type in a text field.
- **Nothing happens on a real node:** pick the correct network adapter and use the broadcast address or the node's IP.
