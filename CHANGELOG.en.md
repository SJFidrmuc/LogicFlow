# LogicFlow changes and roadmap

[Česky](CHANGELOG.md) · **English**

What each version brought and what is planned for the next ones. The newest version is at the top, the roadmap is at the end.

- **Unreleased** – changes already merged into `main` (or prepared in a pull request) that will ship in the next version. Every pull request that changes something visible or important adds a line here, in Czech and in English.
- **When a version is released**, the Unreleased section is renamed to the version number with the date and a new empty one is started. The roadmap is updated to match reality. The procedure is in [CONTRIBUTING.md](CONTRIBUTING.md) → Vydání nové verze (Releasing a new version); `python3 scripts/zmeny.py kontrola` checks it in CI and during the release.

Ready-made programs to download: [Releases](https://github.com/SJFidrmuc/LogicFlow/releases).

## [Unreleased]

### Added
- **Microsoft Store (MSIX) packages in the release:** after the ZIPs are attached to a release, the **Balíček pro Microsoft Store** (Microsoft Store package) workflow builds `LogicFlow-X.Y.Z-ms-store-x64.msix` and `...-arm64.msix` from the same `logicflow.exe` and attaches them to the release; they are for uploading to Partner Center (Microsoft signs them). The package version differs from the program's because the Store does not allow a version starting with zero and the fourth number must be 0: 0.4.0 → 1.4.0.0, 0.5.0 → 1.5.0.0, 1.0.0 → 2.0.0.0 (the program itself is unchanged). It is enabled with the `MSSTORE_*` variables in the repository settings; an older release can be done by hand. The program does not change.
- **The `logicflow-podpis` library (signing groundwork, stage E7):** verification of Ed25519 signatures in the Minisign format, `.lfcert` certificates of the root key, the list of revoked keys, canonical JSON for signing and the key fingerprint `LF-XXXX-XXXX-XXXX-XXXX-XXXX` (100 bits). The `algoritmus` field in the certificate (default `ed25519`) is a reserve for other key kinds later. It also builds for WebAssembly; key generation and signing are behind the `podepisovani` feature and are not compiled into LogicFlow. The program does not change yet; the update check and the LogicFlow Klíče program will use it. The format is in `docs/formaty/podpisy.en.md`.
- **Built-in German, French, Polish, Hungarian and Russian:** the packs `crates/logicflow/lang/<code>/logicflow.ftl` (all 410 interface texts) are embedded into the program at build time, so they ship in every release, and are offered in the Language menu and in Settings. The system language is used if it is one of them (e.g. a German system starts the program in German). A file `<code>.ftl` in the `lang` folder replaces the built-in translation. These are machine translations not reviewed by native speakers (author `Claude (Anthropic)`); the help and command names stay in Czech.

### Changed
- **The Microsoft Store version does not check for updates:** the program recognises it by the `WindowsApps` folder, where Windows installs MSIX packages, and in it does not check for a new version on GitHub, does not show Help → Check for updates… or the setting (a note that the Store updates it appears instead). Other versions are unchanged.
- **The simulator stores signal values in a vector type `Signal` (bus preparation, stage E2):** the width is 1 everywhere for now and behaviour does not change (checked by a golden-trace test over all library and help circuits). Gate evaluation, the public interface and the file format stay scalar. Speed measurement: about 7 % slower (123–130 → 134–139 ns per event); the informative `rychlost_simulace` test is run by hand.
- **A net has a width derived from its pins (bus preparation, stage E3, part 1):** the core determines the width of every net in bits and reports a net where pins of different widths meet (`Simulator::has_width_conflict`, `wire_width_conflict`); such a net is simulated as all X and the rest of the circuit keeps running. For now every pin has width 1, so nothing changes in operation or in files; wider pins come with the splitter, merger and tri-state driver in the next part.
- **Function blocks with bus pins and a timing diagram with a bus (bus preparation, stage E4, part 3):** the block's Properties have a **Pins as buses** option – pins of one name (A0–A3, Q0–Q3, …) merge into a single pin of the group width (A[4], Q[4], …), the block's behaviour does not change. The timing diagram also records buses (number input, logic probe, hex display with a bus): a strip with the value in hex, undefined bits as X, a click on the name expands the bit rows. The file format gains a new `type` `block_bus` since 0.5.0 (`docs/formaty`); older versions refuse such a file. This completes stage E4.
- **Bus inputs and outputs (bus preparation, stage E4, part 2):** new elements **Number input** (a 1–64 bit output, the number is entered by clicking in simulation or in Properties as hex / binary / decimal), **Hex keypad** (keys 0–F, output Y = code of the last key, K = pressed), **Hex display (bus)** (a 1–32 bit input, digits per four bits, X and Z marked) and **Logic probe** (a 1–64 bit input, hex and binary). The file format gains four new `type`s since 0.5.0 (`docs/formaty`); older versions refuse such a file. The timing diagram with a bus and function blocks with bus pins remain (part 3).
- **Buses on the schematic (bus preparation, stage E4, part 1):** a bus (a net wider than 1 bit) is drawn with a thicker line coloured by its bits and shows its value in hexadecimal (X and Z per group of four) in the middle of the longest wire; a width disagreement of pins highlights the net in orange, a 0-against-1 collision in red; the Properties of a wire show the value with the width and the error. The Shift+A menu has a **Buses** category (Splitter, Merger, Tri-state driver) whose groups of bits and width you set in Properties. The help describes buses in the Components chapter. Next parts: number input, hex keypad, probe, function blocks and the timing diagram with a bus.
- **Bus components Splitter, Merger and Tri-state driver (bus preparation, stage E3, part 2):** new kinds `splitter` and `merger` with selectable groups of widths (e.g. 8 → 4 + 4 or 1 + 7) and `tristate` with a configurable width; two drivers on one net are combined bit by bit (Z is overridden, equal values hold, 0 against 1 gives a collision X). The file format gains these three `type`s (since 0.5.0, described in `docs/formaty`); older versions refuse such a file. The interface only draws a rectangle for them for now; full support (catalogue, properties, hex values, help) comes with stage E4.
- **Interface themes and colours live in a separate library, `logicflow-vzhled`** (formerly `theme.rs` in the application): the look of the program does not change; the move prepares the LogicFlow Klíče program, which will share the same look. The library also carries the fallback-font test.
- **Help screenshots from version 0.4:** the splash screen (it showed “version 0.3.1”), the window with labelled areas, simulation with the timing diagram, the truth table, function blocks, subcircuits and the flip-flop Properties match the 0.4 look (simulation mode, VCC/GND power in the library, new status bar).
- **The traffic light in the teaching library has coloured lights:** LED L1 red, L2 yellow (amber), L3 green. The library builder supports an output with an LED colour (`vystup_barva`).

### Fixed
- **Program icon on Windows:** the `logicflow.exe` file had the icon only in the window and on the taskbar, not in Explorer, on the desktop or in the task list. The icon (a green waveform on a dark square) is now embedded in the program itself together with the version information (Properties → Details). The icon file is made by the script `scripts/ikona.py`.

## [0.4.0] – 2026-12-04

### Added
- **Language packs – menu and template:** the languages that are found are listed in View → Language and in Settings (language name and translation author from the file header); Settings has the buttons Open languages folder, Reload languages and Save translation template and lists the errors in the pack files. A chosen loaded language gets its own button with its code in the top right corner.
- **Language packs – loading:** files `<language code>.ftl` in the `lang` folder next to the settings file (e.g. `uk.ftl`) are loaded at start-up as further languages; missing texts are taken from Czech, number forms follow the language of the pack, and the system language is used if there is a pack for it. For now the language is set by the `jazyk` key in `logicflow.toml`; the menu comes in the next change; the help and command names stay in Czech. The translation template and the list of languages for the Language menu are ready too.
- **In-program help straight from Markdown:** the F1 window and the Help area show the same text as the help on the web (the files in `docs/napoveda` are embedded into the program at build time). Now with images, tables and links between chapters (a web link opens in the browser); Help → Windows reports a dangerous app opens the answer in the FAQ right away. The hand-copied help in the code is gone, the help is written only once.
- **Element library as a document** (File → New library / Open library…, an Edit library button in the Component library for a personal or writable shared library): the elements are sheets in the Hierarchy, edited just like subcircuits (Tab, simulation, truth table); Element properties… (category, description, translation, author, licence, version, identity) and Library properties… windows; a test area for trying out the elements (not saved). Ctrl+S saves the `.lflib` – a changed element gets a version one higher, unchanged ones keep theirs; the saved library shows up in the panel right away.
- **Exporting a subcircuit into a library** (Hierarchy → Export to library…, also right-click on a subcircuit in the Hierarchy and on its symbol in the schematic): into a personal library, a shared folder that is not read-only, or a new personal library. Name, category (built-in or custom), description, Czech translation, author and licence from the Settings. The used subcircuits are written with it (unchanged ones are not duplicated). A subcircuit that comes from the chosen library can be saved as a **new version of the element** or as a new element; in the project it then gets an origin record from this library. The library is written safely (temporary file and rename) and read again from the file before writing.
- **Origin record of a library element:** an inserted subcircuit remembers the library, the kind of source (built-in, personal, shared folder) and the element version; it is shown in the Hierarchy and in the tooltip over the subcircuit. It is saved with the project (the `origin` field of a subcircuit) and carried over to another project through the clipboard; the project opens even without the library. The basis for a later offer to update the element.
- **Update check** (on by default, turned off in Settings): once a day at start in the background; if a newer version exists, a bar below the top bar appears after the splash screen – What's new, Download (the package for the system), Remind me later, Skip this version. Manually Help → Check for updates…. Only the small file `latest.json` is downloaded, which the release workflow now attaches to every release (`scripts/zmeny.py latest`); nothing is sent, it works through the system proxy and with the system certificates.
- **Splash screen** at start: logo, version, description, author and website in the middle of the window; it disappears by itself within 1.5 s at most, at once with a click or a key, and is not shown when a file is opened. Turned off in Settings (key `uvodni_obrazovka`).
- **Schematic image export PNG / SVG** (File → Export image…, Ctrl+E; right-click the selection → Export image of the selection…): the whole schematic or the selection, a light look for documents or the program theme, colours from the simulation or shades of grey for printing, grid, transparent background, PNG at screen resolution, 150 or 300 DPI (with the resolution recorded, so Word inserts it at the right size); preview and size in the window, **copying the image to the clipboard** for Word and PowerPoint. SVG is a vector image with text kept as text; PNG is rendered from it by the resvg library with the same fonts, so both look the same.
- **Dark, light or system theme** (View → Theme, also in Settings; key `motiv` in the settings file). The light theme is for a projector in a bright classroom and pictures for worksheets: light canvas, dark outlines, logic 1 a saturated dark green and 0 a light grey-green, so they differ in brightness too. “Follow the system” switches by itself with the system. The script `scripts/snimky-napovedy.sh` also takes pictures in the light theme (`MOTIV=svetly`).
- **Subcircuit from the selection** (Ctrl+G, context menu, Edit menu): the selected gates and blocks move into a new subcircuit and its symbol takes their place. The inputs and outputs are created from the wires leading out of the selection and the symbol is connected to them right away – the circuit computes the same as before. Switches, push buttons, clocks, LEDs and displays stay outside and give the pins their labels.
- **Importing a finished circuit as a subcircuit** (File → Import as subcircuit…, Ctrl+I): a circuit from a `.logicflow` file is inserted into the project as a subcircuit together with the subcircuits it uses, and its symbol is placed with a click. Named after the circuit properties, otherwise the file; identical subcircuits are not duplicated.
- **LED colour** – red, green, yellow, blue or white (Properties and the context menu); an unlit LED has a dark shade of its colour. **Two-pin LED with an anode and a cathode:** it lights only at A = 1 and K = 0 like a real diode, useful for matrix circuits; switched by the Pins option or added from Shift+A → Outputs. It is not included in the truth table or in the pins of a subcircuit.
- **Circuit properties** (File → Circuit properties…): title, authors, description, licence and school/class are stored in the circuit file (the `info` part, the same keys as in the online circuit library; unknown keys are kept). A new circuit gets the author and licence from the settings, saving records the modification date, and you can add yourself as a co-author of someone else's circuit. The information is shown at the top of the Hierarchy and in the preview of the open dialog.
- **VCC supply and GND ground** with symbols as in electrical schematics (logic 1 and 0, no automatic label). Joining VCC to GND is a **power short**: the net turns red and the schematic and status bar show a message, even when the short is inside a subcircuit.
- **Rolling build from the main branch:** the pre-release “Průběžné sestavení (main)” with packages for all platforms is replaced after every change – new features can be tried without waiting for a release. **Version archive** on the web: a table of all releases × platforms with download links.
- **Finer clock settings:** frequency by a slider 0.1–100 Hz (logarithmic, with a field for typing a number), by the period in ms or by quick choices; can be changed while simulating without a phase jump – the clock continues smoothly.
- **Simulation speed ×0.1 to ×10** in the status bar and the Simulation menu; the status bar shows the simulated time.
- **Step to the next clock edge** (Shift+Right arrow) and **step one whole period** to the next rising edge (Ctrl+Right arrow).
- **Clipboard Ctrl+C / X / V**: copying the selected components with the wires between them, pasting at the mouse pointer (the pasted part follows the mouse, a click drops it); works between sheets and between two LogicFlow windows, subcircuits used come along. Copy, Cut and Paste also in the Edit menu and the context menu.
- **Context menu on the right button** depending on the clicked place: on a component Toggle, Frequency, Inputs, Pins, Bits, Count direction, Open subcircuit, label, Rotate, Duplicate, Move, Delete; on a wire Select / Delete the whole net and Delete segment; on an empty place Add component here, Select all, Fit view and simulation controls. Dragging with the right button still pans. Edits are greyed out in simulation mode.
- Right button also in the Hierarchy (Open and Delete subcircuit, Find in schematic) and in the truth table (Copy as text – into Word or a spreadsheet as columns).
- **Edit mode and simulation mode** (as in DigitalWorks): F5 starts the simulation and locks the schematic – only switches, buttons, panning, zooming, Tab and the clock frequency work; Esc or Shift+F5 returns to editing and the circuit state (flip-flops, counters, LEDs, timing diagram) stays. Amber frame with a SIMULATION badge, the mode in the status bar, the message "Stop the simulation to edit (Esc)". Option Simulation → Allow editing while simulating (off by default).
- The **Simulation** workspace switches simulation mode on: switching to it starts the simulation and locks the schematic, leaving it (or Esc) stops it and returns to the previous workspace.
- Menus show the keyboard shortcut of every item and unavailable items are greyed out; the Edit menu now offers Select all, Deselect, Rotate, Delete and Open subcircuit / back, the View menu switches workspaces.
- Unified list of commands in the program – the basis for the context menu and the toolbar.
- Ctrl+Y as a second shortcut for Redo.
- Overview of changes and the roadmap in this file (Czech and English) – checked in CI; release notes are filled in from it automatically.
- Source code comments in Czech and English in all files; checked in CI, and a copy of the sources with comments in one language only can be exported (`scripts/komentare.py`).
- Element library format `.lflib` in the core (loading, saving, checking, names in several languages, categories) – the basis for libraries in version 0.4; format description and a sample library in `docs/knihovny`.
- **File format specifications** for `.logicflow` and `.lflib` in the `docs/formaty` folder (Czech and English, with JSON Schema): every component and field lists the program version it is supported since, plus a table of which version opens a file; the help has a new section “Which program version opens a file”. CI checks that they match the program and are updated with every version (test `formaty.rs`, `scripts/formaty.py`).
- **Settings file `logicflow.toml`** in the home folder (Windows `%APPDATA%\LogicFlow` – roams with a roaming profile, macOS `~/Library/Application Support/LogicFlow`, Linux `~/.config/logicflow`): readable text with comments, safe writing, an unreadable file is kept as `.bak`. The existing language and symbol settings are taken over. **Edit → Settings…** window: language, symbols, editing while simulating, author name, default licence, personal libraries folder, **shared library folders** (network, OneDrive, club; read-only option), opening the settings folder and restoring defaults. The Documents folder is found via the system known folders (redirection to the network works too).
- **Element libraries in the Component library:** the built-in teaching library “Digital electronics” and personal libraries from the folder `Documents/LogicFlow/Knihovny` (Open folder and Reload buttons), elements by category, search by name and category, the chosen element shows its description, pins, author and licence. An element is inserted as a project subcircuit (a copy) together with the elements it uses – like Ctrl+V at the mouse pointer; names in the interface language. A broken library file is shown as an error, the program does not crash.
- **Teaching library “Digital electronics”** (`docs/knihovny/cislicova-technika.lflib`, built into the program): 36 gate-level circuits of common tasks – gates from NAND and NOR, multiplexers, decoder, comparators, Gray code converters, parity, adders and subtractors, RS and D flip-flops, counters (asynchronous, synchronous, BCD, up/down), shift register, Johnson and ring counters, alarm, fan indicator and traffic light; in Czech and English, every item verified by simulation.
- **Internal circuits of function blocks:** Tab on a block (or right-click → Open internal circuit) opens its gate-level circuit read-only – inputs can be switched and simulated, Tab goes deeper (counter → T flip-flop → D flip-flop from six NANDs) and back, the project stays unchanged; the Insert into the project as a subcircuit button copies it as an editable subcircuit. The circuits are in the built-in library **“Function blocks – internal circuits”** (`docs/knihovny/funkcni-bloky.lflib`): all 45 forms of the blocks (MUX, decoder, encoder, adder, comparator, BCD/7SEG, up and down counter, register, shift register) with pins of the same names, each verified against the simulation of the block.

### Fixed
- Component library: correct Czech gender in the adder name (“Sčítačka 4bitová”).
- Ctrl+R restarts the simulation (the shortcut was in the menu and the help but did not work).
- Keys over the schematic react only to the exact combination (Shift+X no longer deletes like X).

### Changed
- README and the help (Frequently asked questions) now state that the program has been tested on a Raspberry Pi 400 with 4 GB of memory.
- The online circuit library contains all examples and built-in library items of the program; CI checks that a new example or library item also has a circuit in the LogicFlow-obvody library (`scripts/obvody.py`).
- **Version plan split:** 0.4 without buses and the School edition, which come in 0.5; the following milestones moved by one version. Upcoming components in the library and the Memory panel show the new versions (memories 0.6, 74xx chips 0.8).
- The author's name is given with the title everywhere – Mgr. Stanislav Jan Fidrmuc (About window, licence, help, libraries, README); a test checks it.
- In edit mode a switch is toggled by a double-click and a push button pressed by the second press of a double-click – a single click only selects the component, so it is not toggled by accident while moving. Clocks stand still in edit mode.
- Space starts the simulation in edit mode; the Right arrow goes from edit mode to a paused simulation and makes a step.
- Preparation for the future web version (iPhone, iPad, Android, Chromebook): the simulation core does not use files or the system clock and CI also compiles it for WebAssembly; time in the application via `web_time`. The program behaves the same.
- Before building, the release workflow checks that the tag matches the program version and that the version is described in the changelog.
- **Interface texts live in `.ftl` files** (`crates/logicflow/lang/cs` and `en`, Fluent format) instead of a table in the code; the look of the program does not change. The basis for language packs – another language can be added without touching the code. The sentence about pins that could not be connected when a subcircuit is created now declines by count in Czech (“1 vývod”, “3 vývody”, “5 vývodů”).

## [0.3.1] – 2026-11-21

### Added
- The help is written in Markdown (`docs/napoveda`, Czech and English) and is attached to each release as HTML (ZIP), optionally also published on the web (GitHub Pages).
- Language (Czech / English) and symbol style (European / American) are chosen from the system settings on first start.
- Link to the project website [www.logicflow-sim.cz](https://www.logicflow-sim.cz) in the Help menu and the About window.
- Diagram of the application structure and data flow (`docs/architektura.svg`).

### Fixed
- The clock ticks evenly according to real time (before, it ran about three times slower when idle).

### Changed
- GitHub Actions in CI and the release workflow moved to Node.js 24.

## [0.3.0] – 2026-11-20

No separate GitHub release – the content shipped in version 0.3.1.

### Added
- **Function blocks:** multiplexer, decoder / demultiplexer, priority encoder, adder, comparator, BCD to 7-segment converter, up / down counter, register and shift register with an adjustable number of bits; rectangular symbols according to IEC 60617-12.
- **Displays:** seven-segment display and hex display, choice of the pin side.
- **Subcircuits (macros):** project sheets, interface made of switches and LEDs, Tab into a subcircuit and back, nesting up to depth 16; subcircuits are saved in the circuit file.
- **American symbols** (ANSI/IEEE Std 91), switchable in the View menu; settings and window size are remembered between runs.
- File dialog: New folder button.
- Examples: 4:1 multiplexer, decimal counter with a seven-segment display, full adder made of subcircuits.

### Fixed
- Moving components and drawing wires no longer creates unwanted connections; the wire preview marks the joining points.

## [0.2.0] – 2026-11-19

### Added
- **Sequential logic:** RS flip-flop, level-triggered D latch, edge-triggered D, JK and T flip-flops (rising or falling edge), initial state; clock generator with adjustable frequency.
- Simulation restart (Ctrl+R), clock in the timing diagram, Shift+A menu with categories.
- **Help** (F1) in Czech and English as a window and as an area editor; splitting areas (side by side, one above the other).
- Automatic packages for six platforms on the Releases page (Windows x64/ARM64, macOS ARM/Intel, Linux x64, Raspberry Pi).
- Examples: D flip-flop with a clock, 0–7 counter, shift register.

### Changed
- Negation is drawn with the negation indicator (triangle) according to IEC 60617-12.

## [0.1.0] – 2026-11-18

No GitHub release (source code only).

### Added
- **Schematic drawing:** components on a grid with rotation, wires by dragging, junctions, rectangle selection, moving, duplicating, deleting, undo / redo.
- **Simulation:** event-driven simulator with gate delays, values 0 / 1 / X / Z, stepping and oscillation detection.
- Components: switch, push button, constants, gates with 2–8 inputs, LED.
- Properties panel, hierarchy, timing diagram and truth table from the real circuit.
- Saving and opening `.logicflow` files, own file dialog, prompt about unsaved changes.
- Examples: AND / OR, half adder, RS latch made of NOR gates.

## [0.0.1] – 2026-11-18

Project foundation, not released.

### Added
- Blender-style interface: dark theme, splittable areas, Design / Simulation / Analysis / Memory workspaces.
- Simulation core with values 0 / 1 / X / Z and basic gates, Czech and English.
- CI for Windows, macOS, Linux and Raspberry Pi.

## Roadmap

Approximate – the order and content may change. The detailed plan is kept by the project author.

### 0.5 (2027)
- **Buses 1–64 bits wide:** splitter, tri-state buffer, number input, hex keypad, logic probe, function blocks with bus pins.
- **School edition:** classroom settings with locking, Classroom administration, school libraries (teacher's and class exchange folder).
- **Expanding the schematic:** right-click a subcircuit or block → Expand, or the whole schematic at once – one level or down to gates and flip-flops, in a read-only view with framed instances; saving the expanded circuit as a new project.
- **Built-in German, French, Polish, Hungarian and Russian** (a small addition approved for 0.5): the packs are part of the program and the release. They are **machine translations** not reviewed by native speakers; corrections are welcome, and the note will change after a review.
- **Signed files from GitHub:** the new version information, package checksums and libraries are digitally signed (Ed25519, Minisign) and the program verifies the signature; verified libraries are marked "✓ LogicFlow". GitHub attestations of the packages, a warning about unofficial builds. The author manages the keys with a separate program, **LogicFlow Keys**, which looks the same as LogicFlow.

### 1.0 (2027)
The former plan for 0.6, released as **1.0**: the first number is non-zero from now on, so the Microsoft Store package has the same number as the program (1.0.0 → 1.0.0.0). Version 0.5 will not go to the Store (the Store does not accept 0.x versions).
- ROM, RAM and EEPROM memories with a hex editor.
- Toolbar with icons in two forms: compact, and large icons with tabs (touch, projector).
- Subcircuit interface pads (subcircuit inputs and outputs with a name and order, also bus pads), LEDs inside a subcircuit as indicators on its symbol (a small dot next to the label) and net labels – connection by name without wires, also for VCC and GND.
- **Matrix circuits:** 4×4 and 3×4 matrix keypad, 5×7 and 8×8 dot-matrix LED display with afterglow (scanning and display multiplexing).
- **Segment colour of displays:** the seven-segment and hex displays can be set to red, green, yellow, blue or white, like LEDs; the display background stays dark.
- **Teacher signatures (school edition):** a teacher creates a key in the program and sends a certificate request; students recognise signed libraries and exercise assignments by the mark "✓ teacher's name, school" and are warned about changes after signing. The author handles the requests in LogicFlow Keys.
- **Ways of distribution – three variants of the same program:** portable (ZIP / tar.gz, the program in one file with its libraries), a **Windows installer** (Inno Setup, per user without administrator rights: Start menu, association of the `.logicflow` and `.lflib` extensions, uninstall; x64 and ARM64) and a **Microsoft Store package** (MSIX x64 and ARM64, signed by Microsoft; update check switched off, the Store updates the program; materials and texts for Partner Center). The release workflow builds all three from the same `logicflow.exe`. While working on 0.5 care is taken that nothing prevents building the Store package (writes only to the user profile, no reliance on the program folder).

### 1.1 (2027)
- VHDL export.

### 1.2 (2027)
- 74xx series chips (DIP package with VCC and GND pins), PDF manual, sample exercises.
- **CMOS chips:** a choice of family LS (TTL) / HC / HCT for 74xx chips that affects the simulation (unconnected input, delay), and selected 4000 series chips (CD4xxx).
- Two-pin button and switch, pull-up resistor, open-collector outputs.

### 1.3 (September 2027)
- Version for teaching.
- Support development link in the Help menu and the About window (voluntary donation, no reminders in the program).

### Around version 1.3 and later
- **Web version** for iPhone, iPad, Android and Chromebooks (in the browser, installable on the home screen) with touch control.
- Online circuit library directly in the program.
- Verilog, Karnaugh maps, uploading to an FPGA, exercises with automatic checking.

[Unreleased]: https://github.com/SJFidrmuc/LogicFlow/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/SJFidrmuc/LogicFlow/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/SJFidrmuc/LogicFlow/releases/tag/v0.3.1
[0.3.0]: https://github.com/SJFidrmuc/LogicFlow/compare/v0.2.0...v0.3.1
[0.2.0]: https://github.com/SJFidrmuc/LogicFlow/releases/tag/v0.2.0
[0.1.0]: https://github.com/SJFidrmuc/LogicFlow/commit/2d78684
[0.0.1]: https://github.com/SJFidrmuc/LogicFlow/commit/78db4ae
