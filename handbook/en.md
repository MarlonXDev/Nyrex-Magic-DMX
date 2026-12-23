# Nyrex Magic DMX Handbook

Nyrex Magic DMX controls lights over DMX from your desktop. You patch your fixtures, build looks as scenes, chasers and effects, and play the show with mouse, keyboard and hotkeys on the virtual console. No hardware controller is needed. The DMX goes out over the network as Art-Net, sACN or OSC, for example to real DMX nodes or to HNode for VRSL worlds in VRChat. Shows are saved as `.nmdx` files.

Open this handbook at any time with **F1** or **Help > Handbook**. Click a chapter on the left to jump to it; the chapter you are reading is marked.

Blue underlined words are links. They jump to another chapter or open the tab they name, and **Back** at the top left returns to where you were. The search box finds every chapter that contains all the words you type, marks them in yellow and shows the number of hits next to each chapter; Enter jumps to the first hit. The meaning of the small channel icons is listed under [Channel icons](#Channel icons).

![The main window with the Virtual Console](img:main)

## Quick start

1. Open [Inputs / Outputs](tab:io). Universe 1 already sends **Art-Net to 127.0.0.1**. That reaches HNode or any other Art-Net receiver on the same PC. For lights on your network see [Universes, inputs and outputs](#Universes, inputs and outputs).
2. Open [Fixtures](tab:fixtures) and press **+ Add fixture**. Pick a fixture on the left, choose the mode, how many you have and the start address, and press **Add**.
3. Open [Functions](tab:functions) and press **+ Scene**, or pick a ready-made effect in the [Effect gallery](#Effect gallery). Tick the fixtures that belong to the scene, set the values, and press **▶ Test** to see it on the lights.
4. Open [Virtual Console](tab:console), press **Edit**, then **Buttons for all functions**. Press **Done**.
5. Click the buttons to play your show. Save with **Ctrl+S**.
6. To plan a whole set in advance, lay it out on the [Show timeline](#Show timeline).

## The window

### Menu bar and tabs

The top row holds the two menus and the work areas.

- **File** has New show, Open, the recently opened shows, Save, Save as, Versions, Change history, the imports from QLC+ and Unity, the stage window, Settings and Quit.
- **Help** opens this handbook and the About window.
- The tabs **Fixtures**, **Functions**, **Virtual Console**, **Simple Desk**, **Inputs / Outputs**, **Monitor**, **Show** and **Stage** are the work areas. Hover over a tab to see what it is for.

**Session** at the top right opens the shared session. When people are connected, it shows a colored square with the first letter of each name, and small marks above the tabs show where everybody is working.

When a new version is out, a purple bar appears above the menus. **Update now** installs it, **What's new** shows the release notes, the X hides the bar until later (a small orange button at the top right brings it back).

Settings, the handbook and About open as a window in the middle of the screen. The program behind it gets darker. Close the window with the **X** at the top right, with **Esc** or by clicking next to it.

### Master strip

The strip below the tabs is always visible:

- **BPM** is the global tempo. Drag the number, type a value, or press **TAP** in time with the music. The small light next to it blinks on every beat.
- **GM** is the Grand Master. It scales all dimmer and color channels. 100 % is full, at 0 % everything is dark.
- **ACTIVE** shows how many functions are running.
- **BLACKOUT** switches all dimmer and color channels to zero until you press it again. Positions and other channels stay where they are, so moving heads do not jump.
- **STOP ALL** stops every running function.
- **BLIND** starts the blind mode, see the chapter Blind mode.

### Status bar

The bottom line shows how many outputs are active, how many packets were sent, the engine rate, and the name of the open show (a dot means unsaved changes). When something is wrong, a red or yellow counter appears; click it to open Errors & conflicts.

### Help markers and tooltips

A small **?** next to a heading explains that area. Hover over it, or over almost any button, fader or tab, to see a short explanation.

## Shows and files

- **File > New show** (Ctrl+N) starts an empty show with four universes. Universe 1 sends Art-Net to 127.0.0.1.
- **File > Open** (Ctrl+O) opens a `.nmdx` file. A double-click on a `.nmdx` file in Windows opens it too.
- **File > Save** (Ctrl+S) and **Save as** (Ctrl+Shift+S) write the show. If the show has no name yet, the file name becomes its name.
- The last show opens again on the next start. You can switch that off in Settings > General.
- Before an update installs, unsaved changes are kept and reopened after the restart.

### Versions

The program saves your show in the background, every 2 minutes when something has changed, and every time you press Save. **File > Versions** lists these versions with their time and size. Select one and press **Restore this version**; the current state is kept as a version first, so nothing is lost. The list also has the interval (1, 2, 5 or 10 minutes, or off) and **Save a version now**.

Older versions are thinned out: the newest 30 stay, then one per hour for three days, then one per day for two months. If the program was not closed properly, the next start offers the last automatic version.

### Change history and undo

**Ctrl+Z** and **Ctrl+Y** work on every tab. **File > Change history** lists all changes since the show was opened, with time, person and what was changed. **Take back** undoes only this one change and keeps everything that came later; **Restore** brings it back.

Only one copy of the program can run at the same time, so two copies never send different values to the same lights. Starting it a second time brings the open window to the front; a `.nmdx` file you double-click opens in that window.

## Universes, inputs and outputs

### Universes

A universe is 512 DMX channels. A new show has four. On **Inputs / Outputs** the list on the left shows every universe with its outputs (OUT) and input (IN). **+ Universe** adds one, **− Universe** removes the selected one; that only works when no fixtures are patched to it. Rename a universe in the field at the top right.

Each universe can have **several outputs at the same time**, for example Art-Net to HNode and sACN to a node on stage. Add one with the buttons under the outputs, switch it on or off with its switch, and remove it with the X. The list on the left shows in plain words where each universe sends to.

### Overview of all connections

**Overview** at the top of the universe list shows everything at once, like the input/output page of QLC+:

- A table with every universe, its fixtures, where it sends to, what it listens to and how many of its 512 channels are above zero. A green dot means the output is on, a blue dot means data is coming in right now. Click a row to change that universe.
- **Network adapters** lists the adapters of this PC and which universes send or listen on each one.
- **MIDI devices** lists the plugged-in MIDI inputs and outputs and what each one is used for: as a controller or as the input or output of a universe. **Refresh** looks again after you plug something in.
- **Loopback lines** shows which universe writes to a line and which one reads it.
- **Physical controllers** shows at a glance whether a MIDI controller, OSC control and DMX inputs are ready. **Controller settings** opens the page where you switch controllers on.

![The overview on Inputs / Outputs](img:io)

### Art-Net

Art-Net is the most common way to send DMX over a network.

- **Send to**: **This PC** for programs on this computer such as HNode, **Broadcast to the network** for every Art-Net device on your network, or **One device** for a single node; then enter its address.
- **Network adapter**: the network card the data leaves from, shown by its name, for example *Ethernet* (cable) or *WLAN* (wireless). Only the names are shown. **Show network addresses** at the bottom adds the addresses; these are addresses inside your home network, not your internet address.
- **Art-Net universe**: the universe number on the wire. Universe 1 in the show is Art-Net universe 0, like in QLC+. Net, Sub and Uni are shown next to it.
- **Port**: 6454 is the Art-Net standard. Only change it if a receiver asks for it.

### HNode and VRSL

HNode listens for Art-Net on port 6454 on all adapters and turns it into the video grid that VRSL worlds read. To feed it from the same PC:

1. On **Inputs / Outputs** select Universe 1 and press **Use Art-Net 127.0.0.1 for this universe**.
2. In HNode keep the Art-Net address `0.0.0.0`, port `6454`, and choose the serializer **VRSL**.
3. More universes: give Universe 2 Art-Net universe 1, Universe 3 Art-Net universe 2, and so on.
4. Check the status bar: the packet counter must go up.

Keep the **Art-Net input** of Nyrex Magic DMX switched off on the HNode PC. Usually only one program can listen on port 6454, and HNode needs it. If both are on, Errors & conflicts shows a warning.

### E1.31 (sACN)

sACN is used by many newer nodes and LED controllers. With **Multicast** the packets go to the standard multicast address for that universe; without it, enter a target IP. sACN universes start at 1. **Priority** 100 is normal; a receiver that merges several sources takes the higher priority.

### OSC

OSC sends every changed channel as a value from 0.0 to 1.0, for example to TouchDesigner. The default path `/{u}/dmx/{c}` and port 9000 + universe match QLC+. In the path, `{u}` and `{c}` count universe and channel from 0, `{U}` and `{C}` from 1. All channels are sent again every few seconds.

### Loopback

A loopback output copies a universe to a numbered loopback line. Another universe can use that line as its input. That way one universe can be fed into another inside the program.

### MIDI

A universe can also send and receive MIDI, the same way the MIDI plugin of QLC+ does. Choose the **MIDI device** and the **MIDI channel** (1 to 16):

- DMX channels 1 to 128 are control changes 0 to 127.
- DMX channels 129 to 256 are notes 0 to 127.
- MIDI values 0 to 127 become DMX values 0 to 255, and back.

As an **output** this drives motor faders, LED controllers or another program over MIDI; only changed channels are sent. As an **input** a fader box or a lighting desk with MIDI can play a universe directly. On Windows only one program, and only one place in this program, can open a MIDI device. Use a device either here or as a controller in [Controllers (MIDI)](#Controllers (MIDI)), not in both.

### Inputs and passthrough

Each universe can have one input: Art-Net, sACN, OSC, MIDI or loopback. Choose the type, the adapter, the port and the universe number to listen to. With **Passthrough** the received values are mixed into the universe; the higher value wins for each channel. The text under the input shows whether data arrives. Input channels can also control console widgets (see External control).

## Fixtures

### Adding fixtures

1. Press **+ Add fixture**.
2. Search for the manufacturer or model on the left, or open a manufacturer group with a click, and click the fixture.
3. Choose the **mode** (the channel layout your fixture is set to).
4. Set the **name**, the **amount**, the **universe** and the **start address**. **Next free** finds the first free address. **Gap between** leaves empty channels between several fixtures.
5. The line below shows which channels will be used, and the channel list shows the layout. Press **Add**.

Several fixtures get numbers after the name, for example Par 1, Par 2.

### The fixture library

- **Generic** fixtures: dimmer, RGB, RGBW, RGBA, RGBWAUV, moving head spot and wash, strobe, fog machine, laser, and generic devices with 2 to 32 channels.
- **VRSL** moving head and static light for VRChat worlds.
- **Own** marks your own fixtures. Add them with **Library > Import fixture file**, or put `.nmdxf` or `.qxf` files into the fixture folder (**Open fixture folder** in the Add fixtures window or in the Library menu) and press **Reload**. See [Fixture files (.nmdxf)](#Fixture files (.nmdxf)).
- **QLC+** marks fixtures from the QLC+ library on this PC. If QLC+ is installed, its library and your own QLC+ fixtures are found when the program starts. **Library > Rescan QLC+ fixtures** looks again, for example after you made a new fixture in QLC+.

All groups start closed, so the list stays short; click a group to open it. While you search, every group with a match is open. Click the **star** in front of a fixture to add it to **Favorites**, which is always the first group. The same fixture never shows up twice, even when it is built in and also in your QLC+ library.

### Fixture files (.nmdxf)

Nyrex Magic DMX has its own fixture format, `.nmdxf`. It is plain JSON text, so it can be read and changed in any text editor, shared with friends or kept on GitHub. A file holds the manufacturer, the model, and every mode with its channels, each with a name, a type and optional ranges:

```
{
  "format": "nyrex-magic-dmx-fixture",
  "format_version": 1,
  "manufacturer": "Generic",
  "model": "RGBW Par",
  "modes": [
    { "name": "5 channel", "channels": [
      { "name": "Dimmer", "kind": "Dimmer" },
      { "name": "Red", "kind": "Red" },
      { "name": "Green", "kind": "Green" },
      { "name": "Blue", "kind": "Blue" },
      { "name": "White", "kind": "White" }
    ] }
  ]
}
```

- **Save to my library** in the fixture editor stores a fixture as `.nmdxf` in your fixture folder, so it shows up under Own next time.
- **Save as file (.nmdxf)** writes it anywhere, for example to send it to someone.
- **Import fixture file** reads `.nmdxf` and QLC+ `.qxf` files. A double-click on a `.nmdxf` file in Windows adds it to your library too.

The channel types are the ones listed under [Channel icons](#Channel icons).

### Editing fixtures and channel types

Click a fixture in the list to edit it on the right. You can change its name, universe and address, rename channels, add or remove channels, and set the **type** of each channel.

The type matters:

- **Dimmer** and the colors (red, green, blue, white, amber, UV, lime) mix by the highest value (HTP) and follow the Grand Master and Blackout.
- All other types (pan, tilt, gobo, color wheel, strobe and so on) take the newest value (LTP).
- Effects use the types to find colors, dimmers, pan and tilt. A color effect needs red, green and blue channels; a movement effect needs pan and tilt.

Fixtures imported from QLC+ without a definition get generic channels. Set their types here and effects will work with them.

**Highlight** sets a fixture to full white so you can find it; press it again to release. **Delete** removes the fixture and its values from scenes, effects and widgets.

### Address map

The bar at the bottom shows each universe from channel 1 to 512. Grey blocks are fixtures, the selected one is orange. Hover over the bar to see which fixture uses a channel. Overlapping fixtures are listed in Errors & conflicts.

## Functions

The Functions tab lists everything your show can play, grouped by type. The light in front of a name is green while it runs. Click a name to edit it, click the small ▶ on the right or double-click the name to start or stop it. Search with the field at the top.

### Scenes

A scene is a fixed look: chosen values for chosen channels.

1. Press **+ Scene** and give it a name.
2. Open **Fixtures in this scene** and tick the fixtures.
3. Each fixture shows its channels. Only **ticked channels** belong to the scene; channels without a tick are left alone when the scene runs.
4. Set the values with the sliders. RGB fixtures have a color button, and channels from QLC+ definitions have a list of their functions (for example gobo or color names).
5. Press **▶ Test** to see it live.

**Capture current output** copies what the lights show right now into the scene, for example a look you set on the Simple Desk. **All to 0** and **Dimmers to full** are shortcuts. **Fade in** and **Fade out** soften starting and stopping.

### Chasers

A chaser plays scenes one after another.

1. Make the scenes first.
2. Press **+ Chaser**, then **+ Step** or **Add all scenes**.
3. For every step choose the scene, the **fade** (time to blend into the step) and the **hold** (time the step stays).
4. Choose the order: loop, ping-pong, single shot or random.

With **Time in beats** fade and hold count in beats of the global BPM, so the chaser follows TAP. A step with fade 0 and hold 0 waits until you press Next (on a cue list or a Next button). **Apply times to all** copies the times of the last step to every step. Use the arrows to reorder steps and X to remove one.

**Cue lists with GO.** Tick **GO** on a step and the chaser stops there after the step's fade and waits until you press GO. That turns a chaser into a theatre-style cue list: some cues follow on by themselves, others wait for you. Press GO with the GO button of a cue list widget, **Ctrl+G** (Ctrl+Shift+G goes back), a MIDI or OSC button, or the web remote. The cue list widget on the console shows a large GO button, Back and Stop, the cue that is playing with a progress bar and, in green, the cue that comes next. Click a cue in the list to jump to it.

### Effects

Effects create values live. Choose the effect type, then the fixtures, in the order the effect should run across them. The quickest start is the [Effect gallery](#Effect gallery). There are 55 effect types:

- **Intensity**: pulse, saw up, ramp down, blink, strobe, chase, bounce chase, flicker, sparkle, fire, lightning, breathe, heartbeat, random strobe, scanner, strobe burst, build-up, center out, odd / even.
- **Color**: rainbow, color fade, color chase, police, color strobe, random colors, two colors alternating, color sparkle, gradient wave, rainbow strobe, color center out.
- **Movement**: circle, figure eight, horizontal and vertical line, square, diamond, fan, random movement, ballyhoo, tilt wave, pan sweep, tilt sweep, spiral, cross, pendulum, flower, triangle, star, Lissajous loop, scissors, tilt fan, bounce, chaos, circle fan, swing.

![The effect editor](img:effect)

The editor is built from top to bottom:

- **Effect**: the type, with a short description and a live **preview** below.
- **Lights**: only fixtures that can do this effect are listed (moving heads for movements, RGB lights for colors). Click a light to add or remove it; the number shows the order in which chases and waves run. **Use all fitting** adds all of them. When you change to an effect of another kind, the fitting lights are picked for you, and a yellow line tells you when no light is chosen.
- **Timing**: **Own tempo** with Slow, Normal or Fast (or the slider), or **Follow the beat** with one run taking ½ to 16 beats of the global BPM.
- **Lights all together / one after another**: how much the lights are shifted against each other. One after another makes waves and chases.
- **Size** from small to big for movements, **Colors** for color effects, **Color** for RGB lights in intensity effects.
- **More settings**: reverse direction, width (how long a light stays on in blink, chase and sparkle), the center of movement shapes, **Light on automatically** and the white channel.

**Light on automatically** is on by default. While the effect runs it turns the dimmer up, and for moving heads also white, as long as nothing else controls brightness or color. So a movement is never running in the dark, and a chase on RGB lights is visible without setting a color first. As soon as a scene, preset or effect sets the brightness or color, that one is used.

### Effect gallery

**Effect gallery** under the new-function buttons shows over 45 ready-made effects as cards, each with a moving preview, so you see what an effect does before you use it. The tabs at the top filter by **Movement**, **Color** and **Light and strobe**. Hover over a card for a short description; the line under the name tells how many lights of your show fit.

Among them are big movements such as Ballyhoo, Chaos, Circle fan, Swing or Crossing beams, color effects such as the pink and blue gradient wave or the rainbow strobe, and intensity effects such as Scanner, Strobe burst, Center out and the 16-beat Build-up that gets faster until the drop. A click creates the effect with all fitting lights of your show already chosen: moving heads for movements, RGB fixtures for colors. Change it afterwards like any other effect. The same effects are in the library of the [Show timeline](#Show timeline).

![The effect gallery](img:gallery)

### Collections

A collection starts and stops several functions together, for example a color scene plus a movement effect. Tick the functions that belong to it.

### Pixel maps

A pixel map treats your RGB lights as the pixels of one picture and plays a pattern over them: rainbow, gradient, wave, rings, plasma, a moving bar, sparkle, rain, fire, or a picture file (PNG or JPG).

1. Press **+ Pixel map**. The grid is filled with all lights that have red, green and blue.
2. Set the grid size to match how the lights hang, for example 8 columns × 2 rows. **Fill with all RGB lights** fills it row by row; **Fill in zigzag** runs every second row backwards, the way LED bars are often wired.
3. To place a light yourself, pick it in the **Place** row and click a cell. Right-click empties a cell.
4. Choose the pattern, the colors, the speed (or **Follow BPM** with a length in beats), the direction and the size. The grid shows a live preview.

**Open dimmer** puts dimmers to full while the pixel map runs, **Use white channel** sends the white part of a color to a white LED. A pixel map can go on a console button, into a collection or onto the show timeline like any other function.

## Virtual Console

The virtual console is where you play the show. It can have several pages; switch them with the page buttons or Page Up and Page Down.

### Playing

- Click a **button** to start or stop its function. A running function has a lit light and a colored frame.
- Drag a **fader** up or down.
- Drag in an **XY pad** to move moving heads.
- Hold the **right mouse button** and drag to move around the page; the page goes on to the right and down as far as you need. The mouse wheel scrolls (with Shift sideways), **Back to start** at the bottom right jumps back. This works in edit mode too.
- Click a color in a **color picker**; **Off** gives the fixtures back to the show.
- In a **cue list**, click a step to jump to it, use ◀ ▶ to go back or on, ■ to stop.

### Edit mode

Press **Edit** at the top right. Now you can:

- **Add** widgets with the buttons in the second row.
- **Move** a widget by dragging it, **resize** it by dragging its bottom right corner. Everything snaps to the grid (change the grid size next to it).
- **Select** a widget to set it up in the panel on the right: caption, color, position, size, what it does, its hotkey and external control. For a button that starts an effect, the panel also lists the fixtures of that effect, so moving heads for a movement can be ticked right there; **Use for all movement buttons on this page** copies the list to the other effect buttons of the same kind.
- Add pages with **+**, rename them in **Page name**, remove them with **Delete page**.
- **Buttons for all functions** adds a button for every function that has none on this page yet.

Keyboard shortcuts in edit mode: **Ctrl+C** copy, **Ctrl+X** cut, **Ctrl+V** paste, **Ctrl+D** duplicate, **Ctrl+Z** undo, **Ctrl+Y** or **Ctrl+Shift+Z** redo, **Delete** or **Backspace** removes the selected widget, the **arrow keys** move it by one grid step (with Shift by five), **Esc** clears the selection. Copied widgets can also be pasted into another show. **Undo** and **Redo** are also buttons in the edit row.

Press **Done** to play again.

### Widgets

- **Button**: toggle a function on and off, flash it while held, blackout, stop all, tap tempo, or next/previous step of a chaser.
- **Fader**: function intensity (also starts and stops the function), channel level for chosen channels, Grand Master, BPM (60 to 200), or effect speed (0.25× to 4×).
- **XY pad**: the box with the point, like in QLC+. Click or drag in it and the chosen moving heads follow: left and right is pan, up and down is tilt, with 16-bit precision if the fixture has fine channels. Shift+drag moves finely, a double-click gives the heads back to the show. **Fan** in the settings spreads the heads left and right around the point. The **+** under the pad saves the current position as a numbered button; a click on it moves the heads there again.
- **Speed dial**: a dial for the global tempo. Drag it up or down or use the mouse wheel (Shift for small steps). The buttons below halve, lower, tap, raise and double the BPM; the light blinks on the beat.
- **Clock**: time of day, a stopwatch or a countdown, for example for set times. Click it to start or stop, **Reset** sets it back. A finished countdown blinks red.
- **Frame**: a box with a title that groups widgets. In edit mode, drag it by its title bar and everything that lies completely inside moves along. As a **solo frame**, only one button inside runs at a time: starting one stops the others, like a radio button.
- **Color picker**: twelve colors and Off for the chosen RGB fixtures.
- **Cue list**: the steps of a chaser with their times.
- **Label**: a heading to structure the page.
- **Preset**: one click sets a brightness, a color or a position for chosen fixtures (see Presets).

### Presets

Presets are ready-made rows of buttons. In edit mode open **Presets** in the second row:

- **Brightness row**: 100 %, 75 %, 50 %, 25 %, 10 % and Off for every fixture with a dimmer.
- **Color row**: twelve colors for every RGB fixture.
- **Position row**: Center, Audience, Floor, Straight up, Left, Right and Ceiling for moving heads.
- **Movement row**: ten movements as effects for your moving heads.
- **Effect row**: ten color and intensity effects.
- **New page with all presets** makes a page with all five rows.

Click a preset to switch it on, click it again to give the fixtures back to the show. In each row only one preset is on at a time, so brightness, color and position can be combined. A row uses all fitting fixtures of your show when it is made. To change them, press **Edit**, click the preset and tick the fixtures on the right; **Use these fixtures for the whole row** copies the list to the other buttons of the row. Movement and effect buttons start effects; select such a button in edit mode to tick its moving heads or lights on the right, or use the Functions tab. The last action always wins: starting a scene, chaser or effect takes over the channels it uses from presets, so a color effect replaces a color preset and a movement replaces a position. **Off** ends as soon as you pick a color or start something on those lights. **STOP ALL** stops all functions and releases all presets. A yellow **!** on a preset means it has no fixtures yet. The **?** next to Presets shows this explanation again.

### Hotkeys for widgets

In edit mode select the widget, click the hotkey button and press the key. Combinations with Ctrl, Shift and Alt work. **Esc** cancels, **Delete** removes the hotkey. Flash buttons stay on while the key is held. A key that is used twice shows up in Errors & conflicts.

### External control

Widgets can also be played from a MIDI controller, an OSC app (for example TouchOSC) or a DMX input.

1. For MIDI, switch your controller on in Settings > Controllers. For OSC, switch on **OSC control input** in Settings > General (port 7701 by default). For DMX, give a universe an input on Inputs / Outputs.
2. In edit mode select the widget and click the button under **External control**.
3. Press the pad, move the fader or send the OSC message. The widget learns it.

Buttons react above half, faders follow the value. Flash buttons stay on while a MIDI pad is held.

## Controllers (MIDI)

Any USB MIDI controller works, for example an APC mini, a Launchpad, an X-Touch or a fader box.

1. Plug in the controller and open **Settings > Controllers**. Press **Search again** if it is not listed.
2. Switch it on with its switch. A green dot shows that it is connected.
3. **Last message** shows what the controller sends, which helps to check that it works.
4. Teach pads and faders to console widgets as described under External control.

With **Light up controller buttons** the pads of controllers with LEDs light up while their function runs. On Windows only one program can use a MIDI device at a time; if a device shows an error, close other programs that use it and switch it off and on again.

## Simple Desk

The Simple Desk shows a fader for every one of the 512 channels of the selected universe. Scroll sideways with the scroll bar at the bottom, or jump with **Go to channel** and the range buttons.

Every fixture has a frame around its faders with its name and channel range on top, and a bright line marks where the fixture ends. Each fader shows the channel number, an icon for the channel type, the channel name and a colored line for the type.

- Drag a fader, or use the **mouse wheel** over it (Shift for steps of 10).
- **Right-click** a fader for full, half, zero or release.
- **Double-click** releases the channel.
- **Double-click the number** under a fader to type a value, then press Enter (Esc cancels).

**Values as** at the top right switches all desk numbers between DMX values (0–255) and percent; typed values use the same unit.

A channel you touched on the desk **overrides the whole show** and is marked orange; the counter in the toolbar shows how many are held. **Release universe** and **Release all universes** give them back. The grey fill inside a fader shows what actually goes out.

![The Simple Desk with its channel icons](img:desk)

### Channel icons

Every channel type has its own small icon on the Simple Desk. The type comes from the fixture definition and can be changed in the fixture editor (see [Editing fixtures and channel types](#Editing fixtures and channel types)).

[[icons]]

Color channels show a dot in their color. Dimmer is a half-filled circle, pan and tilt are arrows in their direction, and the fine channels of pan and tilt have small marks on the arrow. Shutter or strobe is a lightning bolt, speed is a double chevron, gobo is a disc with holes, prism a triangle, beam or zoom a cone of light, and a gear marks maintenance channels such as lamp on or reset.

### Palettes

A palette is a stored look for your lights: a color, a position, a beam setting (gobo, prism, shutter) or an intensity. The palette pool sits at the bottom of the Simple Desk.

1. Set the channels on the desk, for example the red, green and blue faders of your pars.
2. Press **Store palette…**, give it a name, choose the type and press **Store**. The palette takes only the desk channels of that type.
3. Click a palette to put it on the desk; it gets an orange frame while it is on the lights. Click again to take it off.

Right-click a palette to **Update from desk** (replace it with the current desk values), rename it (or double-click), add a button for it to the console, or delete it.

Palettes work everywhere: in a scene, **+ Palette** adds a palette, and the scene then takes the palette's values. When you update the palette later, every scene and button that uses it changes with it, so you change "Red" once instead of in twenty scenes. Values you set in the scene itself on the same channel win over the palette. On the console, **Palette button** (in edit mode) puts a palette on the lights like a preset and takes it off again.

## Monitor

- **Channels** shows all 512 values of a universe as a grid. The legend on top explains the colors and short labels (DIM, R, G, B, PAN, TILT, STRB and so on), a bright line marks where a fixture starts, and neighbouring fixtures have different shades. Hover over a cell to see fixture, category and channel.
- **Fixtures** shows every fixture as a card with its current color and brightness, sorted into categories: moving heads, color / LED, dimmers, strobes, effects and other.
- **List** shows every fixture in one line with all of its channels and values, sorted the same way.

## Show timeline

The [Show](tab:show) tab plans a whole set in advance, on a timeline like in a video editor. Scenes, effects, movements and colors become clips on tracks, and the show plays them at the right moment, for one hour, two or three.

![A show with three tracks](img:show)

### Building a show

1. Press **+ New show**. Give it a name next to the list and choose the **Length**; **1 h**, **2 h** and **3 h** set it with one click. The show also grows by itself when you place a clip past the end.
2. The **Library** on the left holds everything you can place: colors, your effects, scenes and chasers, and the effect templates. Search with the field on top.
3. Drag an entry onto a track, or double-click it to place it at the playhead on the selected track. A color or a template creates the matching scene or effect with all fitting lights for you.
4. **+ Track** adds a track. Tracks play at the same time, so one can hold colors, one movements and one strobes. **M** mutes a track, X removes it.

### Clips, fades and colors

- Drag a clip with the left mouse button to move it, sideways in time and up or down onto another track. Drag its left or right edge to make it shorter or longer. With **Snap** on, clips snap to the start, the playhead and the edges of other clips, and an orange line shows where.
- Drag the small white squares at the top corners of a clip to set **fade in** and **fade out**; the slopes show the fades.
- **Select several clips**: drag on an empty spot to draw a frame around them, or Shift+click or Ctrl+click clips one by one. Drag one of them to move all together. **Ctrl+A** selects all.
- **Cut** (Ctrl+K) splits the selected clips at the playhead, or the clips on the selected track if none is selected.
- **Ctrl+C**, **Ctrl+X** and **Ctrl+V** copy, cut and paste at the playhead on the selected track. **Ctrl+Z** undoes, **Ctrl+Y** redoes, also with the Undo and Redo buttons.
- Each clip shows what it does: color effects as colored blocks, light effects as a level curve like an audio wave, movements as pan and tilt lines, scenes and chasers with their colors.
- The panel on the right edits the clicked clip: function, start, length, fade in and fade out. With nothing selected it lists the keys.
- A color clip has its own palette and an **Own color** field. Below it you choose which lights take the color.
- Double-click a clip to open its function in the Functions tab.
- **Delete** removes the selected clips, **Ctrl+D** duplicates them, **Esc** clears the selection.
- In the track header, **T1**, **T2** … mark the target track for pasting and adding. The eye switches a track off and on, the lock protects it from changes, a double-click on the name renames it, and the X on hover removes it.

### Playing a show

- **Space** plays and pauses, **Home** jumps back to the start, the square stops. The blue time readout shows where you are.
- Click or drag on the time ruler to jump to a point; the show plays from there with effects in the right phase.
- The mouse wheel scrolls through time, **Ctrl+wheel** zooms at the mouse, **Shift+wheel** scrolls the tracks, and the right mouse button drags the view. **Whole show** fits everything on the screen.
- A playing show works together with the console. Starting something on the console takes over those lights; **STOP ALL** also stops the show.

### Audio track

Every show has an audio track at the bottom of the timeline for the song or DJ set the show belongs to.

- Click the empty audio track or drag a file onto the window to load it: MP3, WAV, FLAC, OGG and M4A work. The waveform shows where the loud and quiet parts are, so you can place clips on drops and breaks.
- Drag the waveform to move the song in time; it snaps to 0:00, the playhead and clip starts. Right-click for **Start at playhead**, **Show length = end of song**, another file or remove.
- Click the waveform to select it; the panel on the right then shows the start time, volume, mute and the same buttons.

When the show plays, the song plays along and the lights follow the music: the show clock is locked to the song, and when you jump in the show the song jumps too. The eye icon mutes the song without removing it. The audio file is not copied into the show file; it is found again next to the show file, so keep both together when you move them to another PC.

## Stage

The [Stage](tab:stage) tab shows your lights in 3D, like the visualizers of big lighting programs. Moving heads turn with their pan and tilt, colors and brightness follow the output live, and beams and light pools show where every light points. Your venue or VRChat world can be loaded as a 3D model, and the lights light it up.

![The stage with moving heads, washes and pars](img:stage)

The panel on the right works in three steps: **1 Stage model**, **2 Lights**, **3 View**. You can skip the first one and place the lights on the empty floor. The small cross at the bottom right of the view shows the directions: **X** (red) is left and right, **Y** (green) is the height, **Z** (blue) is front and back.

### Loading a 3D model

Press **Load model…** and pick a file:

- A **protected stage** (`.nmdxstage`), see [Sharing the stage without the FBX](#Sharing the stage without the FBX).

- **FBX** (binary, version 7 or newer). A VRChat world can be exported from Unity with the FBX Exporter package: select the world objects, right-click, **Export To FBX**.
- **glTF / GLB**, for example from Blender or from Unity with UniGLTF.
- **OBJ** with its MTL file for the colors.

The model is read in the background, so the program keeps running while a big world loads. Colors come from the materials; textures are shown as their average color. **Scale** sets the size: if the model shows up a hundred times too big, it was made in centimeters, press **×0.01**. **Turn**, **Shift** and **Room light** place the model and set how bright it is without your lights. **Remove** takes it out again. A yellow note appears when the size looks wrong. The model is not copied into the show; keep the file where it is.

### Sharing the stage without the FBX

You do not have to give your FBX to anyone. With an FBX, glTF or OBJ loaded, **Make a protected stage…** turns it into a stage file of its own (`.nmdxstage`):

- It holds only the shape and the colors, merged into one piece, without objects, materials, textures or UVs. It cannot be opened in Blender or Unity and cannot be turned back into an FBX.
- It is encrypted. With **Only open with a password**, nobody can open it without the password, not even in Nyrex Magic DMX. Without a password, every copy of Nyrex Magic DMX can show it, but nothing else can read it.
- **Name** and **Made by** are shown to everyone who opens it.

After saving, the show uses the protected stage instead of your FBX. Give your team the show and the `.nmdxstage` file; the FBX stays with you. A protected stage cannot be saved again or exported. When a stage needs a password, the panel asks for it; **Remember on this PC** saves it so it is not asked again. A lost password cannot be recovered, so keep the FBX.

Keep in mind: whatever a program shows on screen can, with enough effort and special tools, be captured from the graphics card. The protection stops simple copying and editing, not a determined expert.

### Placing the lights

Every fixture of the show appears in the 3D view and in the list, sorted into moving heads and other lights. The dot in front of a name shows its current color, **auto** means it still has its automatic place: moving heads hang in a row on a truss, the other lights in front of it. Click a light in the list or in the view to change it; it is marked orange and shows its X, Y and Z arrows:

- **Position** in meters and **Rotation** in degrees. In the view, **Shift+drag** moves the selected light over the floor and **Alt+drag** changes its height.
- **Hanging** turns the light upside down, as on a truss.
- **Beam angle** is the opening of the light cone. **Pan range** and **Tilt range** must match the fixture (often 540° and 270°), so the heads point the same way as the real ones.
- **Test light** switches the light on in white, so you can see where it points; click again to give it back to the show. **Center** turns a moving head to the middle of pan and tilt; compare it with the real head to check the direction and the ranges.
- With the light selected and the mouse over the view, the **arrow keys** move it by 10 cm, **Page Up / Page Down** change its height, with Shift by 50 cm.
- **Back to automatic** gives the light its automatic place again, **Arrange automatically** does that for all lights.

In the view, drag with the left mouse button to turn the camera, with the right one to move it, and zoom with the mouse wheel. **Front**, **Top**, **Side** and **Angle** jump to fixed views, a double-click on a light centers it. **Beams**, **Floor and grid**, **Light names** and **Haze** set what is shown and how strongly the beams show in the air. **Remember this view** saves the camera in the show, so the stage always opens like that; **Back to remembered view** returns to it.

### Import from Unity

Takes over the VRSL lights of your VRChat world, so you do not have to patch and place them by hand.

1. **File > Import from Unity > Save script** and save the script in your Unity project in a folder called `Editor`, for example `Assets/Editor`.
2. Open your world in Unity and choose **Nyrex Systems > Magic DMX Export**. Tick the lights, the world model or both, and export. You get a `.nmdxunity` file and, with the world model, a `.glb` file next to it.
3. Press **Choose file** in the import window. You see how many lights were found before anything changes; **Import** patches the new ones and places all of them on the 3D stage.

A light that is already patched on the same universe and address keeps its name and is only placed. Several lights with the same address, for example mirrored movers, become one fixture that is shown at every position. Moving heads get their pan and tilt direction from the VRSL settings; for static lights, check the direction and correct it if needed.

The world model stays on this PC. Guests of a session never get the model or its file path, they only see the lights.

### Stage window on a second screen

**Own window** in the view, **File > Open stage window** or **Shift+F9** opens the 3D view in its own window. Drag it onto a second screen and keep the program on the main screen; **Full screen** or **F11** fills that screen, **Esc** leaves full screen. Close the window like any other. The window has its own camera, so the tab and the window can show different views.

## Blind mode

With **BLIND** in the strip at the top you prepare something without anybody noticing. The output keeps running exactly as it is. You work on a draft: edit fixtures, functions, the console and shows, start looks and check them on the 3D stage and in the monitor. All of that is only visible here.

A yellow bar shows that blind mode is on:

- **Apply changes** puts your edits into the live show. What is running at the moment keeps running.
- **Apply and show** also fades the output to the look you prepared. The time next to it is the fade time.
- **Discard** leaves blind mode and throws the draft away.

BLACKOUT, Grand Master and STOP ALL always stay live, and so do MIDI controllers, OSC and the web remote. In a session the others do not see your draft or your mouse pointer while you are in blind mode.

## Session

Several PCs work on the same show at the same time. The show stays on the PC of the **host**, and only that PC sends DMX. The others are **guests**: they open the session in their own Nyrex Magic DMX and see and use the same show.

### Starting a session

1. Press **Session** at the top right and enter your name.
2. Choose how the others reach you: **Over the internet** opens a free Cloudflare tunnel on your PC and gives you a link, without port forwarding and without an account. **In your own network** is for PCs in the same network. Both can be on.
3. Choose what new guests may do and press **Start session**.
4. **Copy invitation** copies the link and the password. Send it to the people you want to invite.

For the first internet session the program loads the small program cloudflared from Cloudflare once and checks it. It only runs while the session is open. The link changes with every session. Cloudflare offers these tunnels free of charge and without a guarantee; if the tunnel is gone, the show on your PC simply goes on.

### Joining

Press **Session**, paste the invitation or the link under **Join a session**, enter password and name and press **Join**. The host sees your name and lets you in. Your own show is put aside and opens again when you leave the session.

Both PCs need the same version of the program.

### Working together

- Everybody has a color, the host is orange. You see the mouse pointers of the others with their names, and marks above the tabs show who works where.
- What somebody is moving or typing in gets a frame in their color and is locked for the others until they let go.
- **Ctrl+Z** only takes back your own changes. The change history shows who changed what.
- A guest can use an own MIDI controller to operate the show.

### Password, waiting room and rights

- Nobody gets in without the password. After 5 wrong tries the address is locked for a minute.
- With the right password a person is in the waiting room. Only when you press **Let in** do they see anything. You choose the rights right there.
- **Watch** sees everything and changes nothing, **Operate** uses buttons, faders and shows, **Edit** also changes the show. Under **Details** you set every right yourself, for example BLACKOUT or the inputs and outputs. You can change the rights at any time.
- **Remove** ends the connection at once. This PC cannot join the session again, and you can set a new password at the same time.
- Everything that is transferred is encrypted with a key made from the password, also inside the Cloudflare tunnel.
- Files, program settings and the stage model are never open to guests. They see audio files only with their name, and outputs with their addresses only if you allow it.

### Backup PC

A second PC in the same network can take over when the PC of the host fails. On that PC tick **Join as backup PC**. It follows the show with all running functions, but does not send.

If the PC of the host is gone for 3 seconds, the backup PC sends DMX and continues at the same place. With **Send local outputs to the PC of the host** outputs to 127.0.0.1 go to the network address of the host PC, which helps when only the program crashed there and VRChat is still running. If automatic takeover is off, press **Take over** yourself.

When the program starts again on the PC of the host, it does not send as long as the backup PC does. **Take control back** hands the output over without a gap in the show. If the host ends the session normally, nothing is taken over.

## Web remote

Control the program from a phone, a tablet or another PC in the same network, in the browser, without installing anything.

1. Open Settings > Web remote and tick **Allow phones and tablets to control this program**. Set a PIN of 4 to 8 digits; without one, everyone in the network can control your lights. The PIN applies as soon as it has 4 digits, without restarting anything.
2. Scan the QR code with the phone, or type the address shown there (for example http://192.168.0.10:8787) into its browser. If Windows asks about the firewall, allow access for private networks.
3. Enter the PIN on the login screen, with the keypad or the keyboard. With **Remember this device** ticked, the device keeps the PIN. After 5 wrong tries the login waits 30 seconds.

The remote has five parts:

- **Console**: your console pages with buttons, presets, palettes, faders, XY pads, color fields, cue lists, clocks and the speed dial. On a phone they are sorted into a grid by their headings; on a tablet and a PC they appear like in the program. The gear button switches between the two layouts.
- **Cues**: every cue list with a large GO, plus a GO for the last used cue list. If no cue list has run yet, GO starts the first one on the console.
- **Show**: play, pause and stop shows, see the time and tap the bar to jump.
- **Desk**: every light with its channels as faders, like the Simple Desk. Drag a fader (or use the mouse wheel) to set a channel, ✕ or a double-click releases it. **Full** and **Off** set the dimmer, **Release** frees the light, quick colors set red, green and blue in one tap. The palettes are on top: tap one to put it on the lights, tap again to take it off. A search field and the universe buttons find lights quickly.
- **Master**: Grand Master, BPM with TAP, GO and Back, BLACKOUT, STOP ALL and Release desk.

The bar at the top always shows BPM (tap it for tap tempo), the Grand Master, BLACKOUT and STOP ALL. On a PC the parts are in a sidebar, and the keyboard works: Space is GO, Shift+Space goes back, T is tap, 1 to 5 switch the parts and F is full screen.

The gear button switches the design between Light, Dark and Midnight, opens full screen and forgets the PIN on this device. In the browser menu, **Add to home screen** puts the remote on the phone like an app. The remote uses the language of the program. Several devices can be connected at the same time; the settings page shows how many. If you change the port, the remote moves to the new port once you stop typing; if the port is busy, the program tries again by itself.

## How the output is mixed

For every channel the program works out one value, about 44 times per second:

1. Running functions in the order they were started. Dimmer and color channels take the highest value (HTP), all others take the value of the newest function (LTP). Fades blend smoothly.
2. Inputs with passthrough are added (highest value wins).
3. Values held on the Simple Desk, XY pads, color pickers and channel faders replace everything.
4. The Grand Master scales dimmer and color channels.
5. Blackout sets dimmer and color channels to zero.

## Keyboard shortcuts

- **F1**: handbook
- **Ctrl+,**: settings
- **Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S**: new, open, save, save as
- **Ctrl+Z / Ctrl+Y**: undo and redo your own changes, on every tab
- **Ctrl+B**: blackout
- **Shift+Esc**: stop all
- **Ctrl+T**: tap tempo
- **Ctrl+Backspace**: stop the last started function
- **Alt+Up / Alt+Down**: BPM up or down
- **Ctrl+Up / Ctrl+Down**: Grand Master up or down, **Ctrl+Home / Ctrl+End**: Grand Master to 100 % or 0 %
- **Ctrl+R**: release all Simple Desk channels
- **Ctrl+G**: GO on the last used cue list, **Ctrl+Shift+G**: back one cue
- **Page Up / Page Down**: previous or next console page, **Ctrl+1 … Ctrl+5**: console page 1 to 5
- **Ctrl+E**: console edit mode on or off
- **F2 … F9**: Fixtures, Functions, Virtual Console, Simple Desk, Inputs / Outputs, Monitor, Show, Stage
- **Shift+F9**: open or close the stage window, **F11** in the stage window: full screen
- On the Show tab: **Space** play and pause, **Home** back to the start, **Left / Right** move the playhead by 1 s (Shift 10 s), **Delete** remove clips, **Ctrl+D** duplicate, **Ctrl+K** cut at the playhead, **Ctrl+C / X / V** copy, cut, paste, **Ctrl+A** select all, **Ctrl+Z / Ctrl+Y** undo and redo, **+ / −** zoom, `\` whole show
- **F11**: full screen

These show hotkeys can be changed in Settings > Hotkeys. Shows made with an older version start with fewer hotkeys; **Add standard hotkeys** adds the missing ones without touching keys you already use. Hotkeys are paused while you type in a text field or while a window like this one is open.

## Importing from QLC+

**File > Import QLC+ workspace (.qxw)** converts a QLC+ show:

- universes with Art-Net, E1.31, OSC, MIDI and loopback outputs and inputs, including IP addresses and universe numbers (MIDI ones start switched off until you pick the device)
- fixtures, with their real channel layout when the fixture definition is found on this PC
- scenes, chasers, sequences, EFX (as movement effects), RGB matrices (as the closest color effect) and collections
- the virtual console: buttons with their keys and colors, faders, cue lists, XY pads and frame titles

A report lists what was converted and what was skipped, for example shows, audio, scripts or USB DMX outputs. An imported Art-Net input is switched off so it does not take port 6454 from HNode. The import is not saved yet: use **File > Save** to keep it as a `.nmdx` file.

## Settings

Open the settings with **File > Settings** or **Ctrl+,**.

### General

Language, design (Light, Dark or Midnight), interface size, DMX refresh rate (44 Hz is the DMX standard), opening the last show on start, using the QLC+ fixture library, and the OSC control input. **Open data folder** shows where settings, logs and your fixtures are stored.

### Updates

- **Look for updates**: on every start, once a day, once a week, or never (then only with **Check now**).
- **While running**: also look quietly every 15 minutes, so a new version shows up a few minutes after it is published, without restarting. If nothing changed, nothing is downloaded.
- **When an update is found**:
  - **Ask me in a window**: on start a window in the middle asks whether to update now; the program restarts by itself. Updates found while the program runs only show the bar, so the show is not interrupted.
  - **Only show the bar at the top**: no window, just the purple bar; click **Update now** when you are ready.
  - **Download in the background, install on close**: nothing interrupts the show; the update is installed when you close the program, and the next start uses the new version.
- **Update log**: show what is new after an update.

The full update log of every version is listed below the options.

### Hotkeys

The show hotkeys with their action. Click the key to change it, X to remove it, **+ Hotkey** to add one. Below them all widget hotkeys of the console are listed.

### Controllers

MIDI controllers, see the chapter Controllers (MIDI).

### Web remote

Turns the web remote on and off, sets the port (8787 unless another program needs it) and the PIN, and shows the address, a QR code and how many devices are connected. See the chapter Web remote.

### Session

Start, join and manage a shared session, see the chapter Session.

### Performance

- **VRChat mode** gives the computing power to VRChat. In the background the window is redrawn only once per second, the stage window ten times per second. By default it switches on by itself when VRChat is running; the status bar shows it. DMX, MIDI and OSC always run at full speed.
- **Frames per second** for the window and the 3D stage. When nothing moves, the program draws less by itself.

### Errors and conflicts

This page lists problems that can stop something from working: overlapping fixtures, universes with fixtures but no output, two universes sending to the same target, keys used twice, buttons without a function, effects without fitting channels, network errors and more.

- **Copy report** copies a summary with version, conflicts and recent errors.
- **Report on GitHub** opens a new GitHub issue with that summary filled in. Write what happened and submit it there.
- **Open log folder** shows the log file.
- **Open crash reports** shows the saved crash reports.

The program is built so that an error does not close it. If something goes wrong anyway, a small note appears at the bottom right and the program keeps running. If it ever closes unexpectedly, a window opens on the next start with the crash report and the buttons **Copy report**, **Report on GitHub** and **Open crash reports**. The report holds the version, what happened and where in the program, and the last log lines. It never contains your computer name, user name, folders or network addresses, so it can be posted in a GitHub issue as it is.

### About

Version, author (NyrexFur / MarlonXDev), links to the GitHub page, all versions and the problem report, the MIT license with its full text, and the open source libraries the program uses.

## Updates

When an update is installed the program closes, the setup runs, and the program starts again with your show. After the restart the update log shows what is **new**, **changed**, **fixed** or **removed**.

## Languages

English is the default. The program has 63 languages built in, from French, Spanish, Portuguese, Russian and Polish to Turkish, Greek, Japanese, Chinese, Korean, Arabic, Persian, Urdu and Hebrew. Switch in Settings > General; the change takes effect at once. Click the language field and type to search: the list filters by the language's own name, its English or German name and its code (for example "japanese", "日本語" or "ja"). Enter picks the first hit, Esc closes the list. The handbook and the update log are in English and German; in the other languages they are shown in English.

Arabic, Persian, Urdu and Hebrew are written from right to left. Their letters are joined and ordered correctly, but the text stays aligned to the left. Scripts that need complex letter shaping, such as Hindi, Bengali or Tamil, are not available yet, because the interface cannot draw them correctly.

To add or improve a language, press **Create language template**, save the file as `xx.json` (for example `fr.json`) in the same folder, set `_code` and `_name`, translate the texts and restart. A `handbook.xx.md` next to it translates this handbook.

## Files and folders

- Shows: `.nmdx` files wherever you save them.
- Settings, logs, your own fixtures and extra languages: Settings > General > **Open data folder**.

## Troubleshooting

- **HNode gets nothing**: Universe 1 needs an active Art-Net output to `127.0.0.1`, the packet counter in the status bar must go up, and the Art-Net input of this program must be off.
- **A color effect stays dark**: the fixture needs red, green and blue channels of the right type, and **Open dimmer** should be on.
- **Moving heads do not move**: the fixture needs pan and tilt channels of the right type.
- **A light does not react to the show**: check the Simple Desk; a held channel overrides the show. Release it.
- **A hotkey does nothing**: close any open window and click into the program; hotkeys pause while you type.
- **Nothing reaches a real node**: pick the right network adapter and use the node's IP or the broadcast address.
- **A MIDI controller does nothing**: check Settings > Controllers. It must be switched on and show a green dot, and Last message must change when you press a pad. Then teach the pad to a widget.
- **A MIDI universe does nothing**: pick the device and the MIDI channel on Inputs / Outputs, and make sure the same device is not also switched on under Settings > Controllers.
- **The show timeline stays dark**: check that the track is not muted (M) and that the clips have lights; the playhead must be over a clip.
- **A guest cannot join**: is the session still open and the link the current one? Each tunnel has a new link. In your own network, allow access for private networks if Windows asks about the firewall.
- **The tunnel does not open**: a firewall may block cloudflared. Press Try again, or use the session in your own network.
- **Nothing happens when the program is started again**: it is already open; the open window comes to the front.
