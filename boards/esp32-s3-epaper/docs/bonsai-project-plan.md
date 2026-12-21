# Bonsai Frame: project plan

A small e-paper frame that shows a **procedurally generated bonsai**: a new one every morning, or whenever you press the button.

- **Board:** Waveshare ESP32-S3-ePaper-1.69-ER2
- **Language:** Rust (`no_std`, `esp-hal`)
- **Estimated effort:** about 12–20 evenings, or 4–6 weeks at 3–4 evenings a week

---

## Contents

1. [The board at a glance](#1-the-board-at-a-glance)
2. [Architecture](#2-architecture)
3. [Roadmap](#3-roadmap)
4. [Part 1: hardware track](#4-part-1-hardware-track)
5. [Part 1: PC track](#5-part-1-pc-track)
6. [Part 2: the bonsai frame](#6-part-2-the-bonsai-frame)
7. [Testing strategy](#7-testing-strategy)
8. [Reference](#8-reference)
9. [Open questions](#9-open-questions)
10. [Optional extras](#10-optional-extras)

---

## 1. The board at a glance

| Part | Chip | Notes |
|---|---|---|
| MCU | ESP32-S3R8 | Xtensa dual-core, 240 MHz, 512 KB SRAM, 8 MB PSRAM, 32 MB flash |
| Display | HINK-T0169A02 (E Ink Spectra 6) | 400×400, 6 colours, **two controllers** (master/slave, one ribbon each: FPC1, FPC2), full refresh about 17–18 s. Same panel family as Good Display GDEH0169E01 (HINK-T0169A01) and Waveshare "1.69inch e-Paper (E)" |
| Power | AXP2101 | powers the panel through its **ALDO2** output, handles battery charging |
| Clock | PCF85063 | RTC with an alarm output, used for the daily wake-up |
| Motion sensor | QMI8658 | 6-axis accelerometer and gyroscope (not used here) |
| Audio | ES8311 + ES7210 | speaker and microphones (not used here) |
| Buttons | KEY (GPIO1), BOOT (GPIO0), PWR | KEY is free for your own use |
| USB | native USB-C | flashing and logs, no separate USB-to-serial chip |

---

## 2. Architecture

Each crate has a single job. Only `bsp` and the projects know about this board.

```mermaid
flowchart TB
    subgraph LIBS["libs/ — portable, no board code"]
        bonsai["<b>bonsai</b><br/>tree generator"]
        epd["<b>hink-t0169a02</b><br/>panel driver"]
    end

    subgraph BOARD["boards/esp32-s3-epaper/"]
        frame["<b>projects/bonsai-frame</b><br/>final firmware"]
        hello["<b>projects/hello</b><br/>bring-up experiments"]
        bsp["<b>bsp</b><br/>pins · I²C · panel power"]
    end

    eg["embedded-graphics"]
    eh["embedded-hal traits"]
    esp["esp-hal"]
    sim["embedded-graphics-simulator<br/>(PC only, dev-dependency)"]

    frame --> bonsai
    frame --> epd
    frame --> bsp
    hello --> bsp
    bonsai --> eg
    epd --> eg
    epd --> eh
    bsp --> esp
    esp -. implements .-> eh
    bonsai -. dev .-> sim
```

| Crate | Knows about | Doesn't know about |
|---|---|---|
| `libs/bonsai` | trees, colour *roles*, `DrawTarget` | any hardware |
| `libs/hink-t0169a02` | this panel's commands, the two-controller split, Spectra 6 colours | which board it's wired to, how it's powered |
| `bsp` | this board's pins, the I²C bus, AXP2101 power for the panel | trees, panel commands |
| `projects/bonsai-frame` | how the pieces fit together, wake-up, sleep | low-level details |

**Folder layout:**

```
libs/
├── bonsai/                    default shell (host Rust + SDL2)
└── hink-t0169a02/
boards/esp32-s3-epaper/        esp32-s3-epaper shell
├── Cargo.toml  .cargo/  .envrc
├── docs/plan.md               this file
├── b/
└── projects/
    ├── hello/
    └── bonsai-frame/
```

---

## 3. Roadmap

Two independent tracks, joining in part 2. **Switch tracks whenever one gets frustrating.**

```mermaid
flowchart LR
    subgraph HW["Part 1 · Hardware track"]
        direction TB
        s1["1 · Backup<br/>factory firmware"] --> s2["2 · hello<br/>logs over USB"]
        s2 --> s3["3 · Panel power<br/>AXP2101 ALDO2"]
        s3 --> s4["4 · Minimal driver<br/>hink-t0169a02"]
        s4 --> s5["5 · bsp crate"]
    end

    subgraph PC["Part 1 · PC track"]
        direction TB
        a["A · Setup<br/>lib + simulator"] --> b["B · Tree<br/>pot → trunk → leaves"]
        b --> c["C · Tests"]
    end

    subgraph P2["Part 2 · bonsai-frame"]
        direction TB
        s6["6 · Tree on the panel"] --> s7["7 · Button"]
        s7 --> s8["8 · Clock (RTC)"]
        s8 --> s9["9 · Daily + deep sleep"]
        s9 --> s10["10 · Battery"]
    end

    s5 --> s6
    c --> s6
    s4 -. "open issue" .-> issue(["epdsi maintainers"])
```

| Step | Track | Sessions | Milestone |
|---|---|---|---|
| 1 | Hardware | < 1 | firmware backed up |
| 2 | Hardware | 1 | logs over USB |
| 3 | Hardware | 1–2 | panel powered |
| 4 | Hardware | 2–4 | **your own pixels on the e-paper** |
| 5 | Hardware | < 1 | clean `bsp` crate |
| A–C | PC | 3–5 | trees you like, tests passing |
| 6–7 | Part 2 | 1–2 | button → new bonsai |
| 8–10 | Part 2 | 2–4 | **runs on battery, new tree each morning** |

A session is an evening of about 2 hours.

---

## 4. Part 1: hardware track

Work in `boards/esp32-s3-epaper/`. direnv loads the ESP shell automatically. Start nvim from inside that folder.

### Step 1: back up the factory firmware

**Why:** your first flash overwrites it, and this is the only moment you can save it.

- [ ] Read the whole 32 MB flash to a file with `espflash read-flash`
- [ ] Store `factory.bin` somewhere outside the repo
- [ ] Note the restore command (`espflash write-bin 0 factory.bin`)

**Done when:** `factory.bin` is saved (32 MB).

### Step 2: `hello`

**Why:** proves the toolchain, flashing and logging work before touching any hardware.

- [ ] Create the board workspace: `Cargo.toml` (workspace, `resolver = "3"`, release profile) and `.cargo/config.toml` (target `xtensa-esp32s3-none-elf`, runner `espflash flash --monitor`, `build-std`)
- [ ] Generate `projects/hello` with `esp-generate`: blocking, no Wi-Fi, no Embassy
- [ ] Move the template's `.cargo/config.toml` settings to the board root; delete any `rust-toolchain.toml` (the Nix shell picks the toolchain)
- [ ] Print a message in a loop
- [ ] Log something when KEY (GPIO1, active low) is pressed

**Done when:** `cargo run` flashes the board, and messages and button presses show up in the terminal.

**Watch out for:** if flashing fails, hold BOOT (GPIO0) while plugging in USB to force download mode.

### Step 3: panel power

**Why:** the panel gets its power from the AXP2101's ALDO2 output, which is **off** until firmware turns it on over I²C. Without this, nothing you send the panel will do anything.

| What | Value |
|---|---|
| I²C bus | SDA = GPIO18, SCL = GPIO17, 100 kHz |
| AXP2101 address | `0x34` |
| ALDO2 voltage | register `0x93`, lower 5 bits = (mV − 500) / 100, so 3.3 V = 28 |
| Output enable | register `0x90`, bit 1 = ALDO2 |

- [ ] Set up I²C with esp-hal
- [ ] **Scan the bus:** log every address that answers (expect `0x34`, the RTC, the motion sensor and the audio chips)
- [ ] Read a harmless AXP2101 register (the chip ID) to confirm reads work
- [ ] Set ALDO2 to 3.3 V, then enable it, **both as read-modify-write**
- [ ] Read both registers back and log them

**Done when:** the log confirms ALDO2 is at 3.3 V and enabled.

> ⚠️ **Careful:** the AXP2101 also powers the ESP32 itself and handles charging. Only touch registers `0x90` and `0x93`, only the ALDO2 bits, and never write blindly. If something goes wrong, unplugging and replugging restores the defaults.

### Step 4: minimal e-paper driver (`libs/hink-t0169a02`)

**Why:** this is the main learning step, and the only real unknown in the project.

**Reference:** Waveshare's [`EPD_1in69e.cpp`](https://github.com/waveshareteam/ESP32-S3-ePaper-1.69-ER2/blob/main/examples/arduino/examples/04_ePaper_Test/EPD_1in69e.cpp) (about 300 lines) and [`DEV_Config.cpp`](https://github.com/waveshareteam/ESP32-S3-ePaper-1.69-ER2/blob/main/examples/arduino/examples/04_ePaper_Test/DEV_Config.cpp). Port them closely; this is a bring-up driver, not a polished crate.

**What makes this panel unusual:**
- **Two controllers**, each driving 200×400 pixels (every other pixel column). Commands go to controller 0, controller 1, or both at once (both chip selects low).
- **One data wire for both directions:** the init sequence reads calibration values back over the same pin.
- **An `MS` (master/slave) pin** on the second controller's ribbon, toggled around the resets.

**Driver structure:** the driver defines a small interface trait ("send a command to controller 0, 1 or both", "send data", "read a byte"). Its logic only uses that trait. The bit-banged implementation lives in `bsp`, so the driver stays portable to other boards.

```mermaid
flowchart TD
    a["Pins + bit-banged SPI<br/>(SCK, bidirectional DATA, CS0, CS1, DC)"] --> b["Reset + MS sequence<br/>wait for BUSY"]
    b --> c{"Read calibration<br/>OTP_VCOM, OTP_PWR"}
    c -- "all 0x00 / 0xFF" --> fix["Check power, pins,<br/>read timing"]
    fix --> b
    c -- "plausible values" --> d["Full init sequence"]
    d --> e["Clear to white<br/>first visible result"]
    e --> f["Clear to each of the 6 colours"]
    f --> g["Framebuffer + split<br/>between controllers"]
    g --> h["DrawTarget<br/>text + shapes"]
    h --> i["Sleep + ALDO2 off"]
```

- [ ] Interface trait and bit-banged implementation (data pin through esp-hal's `Flex`, so it can switch direction)
- [ ] Reset, `MS` handling, waiting for BUSY (released = high)
- [ ] **Read and log the calibration values.** Values other than all `0x00` or `0xFF` prove reading works, before any 17 s refresh.
- [ ] Port the full init sequence, then clear to white
- [ ] Clear to each colour: black `0x0`, white `0x1`, yellow `0x2`, red `0x3`, blue `0x5`, green `0x6`
- [ ] Framebuffer: 4 bits per pixel, 80 KB
- [ ] Split between the two controllers, **unit-tested on your PC first**
- [ ] `DrawTarget`, then draw text and shapes with `embedded-graphics`
- [ ] Sleep sequence, then ALDO2 off
- [ ] **Open an issue on [epdsi](https://github.com/melastmohican/epdsi)** describing the panel (two controllers, reads during init, `MS` pin) and ask whether they'd accept it

How a frame gets to the panel:

```mermaid
sequenceDiagram
    participant MCU as ESP32-S3
    participant C0 as Controller 0 (CS0, primary)
    participant C1 as Controller 1 (CS1)

    MCU->>C0: 0x00 panel setting + 0x10 pixel data (its half)
    MCU->>C1: 0x00 panel setting + 0x10 pixel data (other half)

    par sent to both at once
        MCU->>C0: 0x04 power on
    and
        MCU->>C1: 0x04 power on
    end
    C0-->>MCU: BUSY released

    par sent to both at once
        MCU->>C0: 0x12 refresh
    and
        MCU->>C1: 0x12 refresh
    end
    Note over C0,C1: about 17 s
    C0-->>MCU: BUSY released

    par sent to both at once
        MCU->>C0: 0x02 power off
    and
        MCU->>C1: 0x02 power off
    end
    C0-->>MCU: BUSY released
```

**Done when:** your own Rust code shows text and coloured shapes on the panel.

**Watch out for:**
- Every refresh takes 17 s, so check as much as possible through logs and PC tests first.
- A swapped controller order or half-byte order shows up as stripes or mirrored images. A test pattern with a different marker in each corner catches it immediately.
- If you're stuck, a logic analyzer (about €10) comparing Waveshare's demo with your driver finds missing bytes or wrong delays fast.

### Step 5: `bsp` crate

**Why:** every project on this board needs the same pins, I²C bus and panel power. Write them once.

- [ ] Create `boards/esp32-s3-epaper/bsp/` and add it to the workspace `members`
- [ ] Move into it: the pin mapping, the I²C setup, panel power on/off, and the bit-banged interface for the driver
- [ ] Make `hello` use `bsp` instead of its own copies

**Done when:** `hello` still works, with no hardware setup code of its own.

---

## 5. Part 1: PC track

Work in `libs/bonsai/`, using the default shell (host Rust + SDL2). No board needed.

### Step A: setup

- [ ] `no_std` library crate depending on `embedded-graphics` and a seedable random generator (`rand_core` + a small PRNG)
- [ ] Use `libm` for `sin`, `cos` and `sqrt` if `core` doesn't provide them
- [ ] An `examples/` viewer using `embedded-graphics-simulator` (as a **dev-dependency only**)
- [ ] Viewer: 400×400 window scaled 2×, using **only the 6 Spectra colours**, keys for next, previous and random seed, the seed shown in the title
- [ ] Gallery mode: a grid of 50–100 small trees saved as a PNG

**Done when:** an empty window with the right palette, and a seed you can change with the keys.

### Step B: the tree

Keep **generating** (seed → a list of segments and leaf clusters) separate from **drawing** (that list → shapes, using colour roles). Put all tuning values in one parameters struct.

```mermaid
flowchart LR
    seed(["seed"]) --> gen["Generate<br/>segments, leaves, pot"]
    gen --> model[("Tree description<br/>just numbers")]
    model --> draw["Draw with colour roles<br/>trunk, leaves, pot, …"]
    pal(["Palette<br/>(per target)"]) --> draw
    draw --> target(["Any DrawTarget<br/>simulator · e-paper · PNG"])
```

Build it in this order, looking at each step in the viewer:

- [ ] Ground and pot: layout and proportions
- [ ] Trunk: one thick, slightly curving line
- [ ] Branches: recursive splitting with random angles, getting shorter and thinner
- [ ] Leaf clusters at the branch ends: overlapping circles in green and yellow
- [ ] Colours: the trunk in black, or brown faked with a red/yellow/black pattern
- [ ] Styles picked by the seed: upright (*chokkan*), informal upright (*moyogi*), slanting (*shakan*), cascade (*kengai*)

**Done when:** the gallery has trees you like most of the time.

### Step C: tests

- [ ] **Determinism:** the same seed always gives the same tree
- [ ] **Across thousands of seeds:** everything stays inside 400×400 and the counts stay within limits
- [ ] **Worst case:** the maximum number of segments and leaves, to size fixed-capacity lists
- [ ] **Golden images:** reference PNGs for a few seeds, compared on every test run
- [ ] **`no_std` check:** builds for `thumbv7em-none-eabihf`

**Done when:** `cargo test` passes and the library builds without `std`.

---

## 6. Part 2: the bonsai frame

Work in `boards/esp32-s3-epaper/projects/bonsai-frame/`. It combines `bonsai`, `hink-t0169a02` and `bsp`.

How the finished firmware behaves:

```mermaid
flowchart TD
    sleep(["Deep sleep<br/>image stays on the panel"])
    sleep -- "KEY pressed (GPIO1)" --> rnd["Seed = hardware RNG"]
    sleep -- "RTC alarm (GPIO14)" --> day["Seed = today's date"]
    rnd --> gen["Generate tree"]
    day --> gen
    gen --> draw["Draw into framebuffer<br/>Spectra 6 palette"]
    draw --> pon["Panel power on (ALDO2)"]
    pon --> show["Init + display<br/>about 17 s"]
    show --> poff["Panel sleep + ALDO2 off"]
    poff --> alarm["Set next RTC alarm"]
    alarm --> sleep
```

### Step 6: tree on the panel

- [ ] Spectra 6 palette mapping the colour roles, with patterns for brown and shading
- [ ] Draw a fixed seed and compare the panel with its golden PNG
- [ ] Adjust the palette: real e-paper colours are duller than on a monitor

**Done when:** the panel matches the PNG (allowing for the duller colours).

### Step 7: button

- [ ] On KEY press: new seed from the ESP32-S3's hardware random generator, then generate and display
- [ ] Ignore presses while a refresh is running, and add a minimum delay between refreshes

**Done when:** each press gives a new bonsai.

### Step 8: clock

- [ ] Read and write the PCF85063 time over I²C (look for an existing crate first)
- [ ] Set it once, e.g. by sending the time from your PC over USB

**Done when:** the RTC keeps the right time across resets.

### Step 9: daily wake-up and deep sleep

- [ ] Set the RTC alarm (e.g. 07:00); its interrupt output is on GPIO14
- [ ] Deep sleep with two wake-up sources: KEY (GPIO1) and the RTC alarm (GPIO14)
- [ ] After a wake-up: find out which one woke the board, choose the seed (hardware random or date), draw, sleep again

**Done when:** a new tree appears each morning, and the button still works.

### Step 10: battery

- [ ] Check in the schematic how the board stays on battery (AXP2101, GPIO21 `PWR_OUT`)
- [ ] Run unplugged for several days and note the battery level

**Done when:** it runs for days without USB.

---

## 7. Testing strategy

| What | Where | How |
|---|---|---|
| Tree generation | PC | unit tests, checks across thousands of seeds, golden images |
| Tree appearance | PC | simulator viewer, gallery PNG |
| Driver logic (pixel split, colour encoding, clipping) | PC | unit tests |
| Driver command sequence | PC | a fake interface that records every command, compared with Waveshare's sequence |
| Driver output | PC | framebuffer → PNG helper, golden images |
| `no_std` builds | PC | build both libraries for `thumbv7em-none-eabihf` |
| Panel bring-up | board | log the calibration values, test pattern (colour bars, corner markers, checkerboard) |
| Whole system | board | button, wake-ups, battery life |

**The loop to aim for:** change something → check it in the simulator or tests → only occasionally flash the board.

---

## 8. Reference

### Pins

| Function | GPIO | Notes |
|---|---|---|
| EPD BUSY | 6 | input, released = high (read from controller 0) |
| EPD RST | 7 | both controllers |
| EPD DC | 8 | data/command, both controllers |
| EPD CS0 | 9 | controller 0 (primary) |
| EPD CS1 | 10 | controller 1 |
| EPD SCK | 11 | bit-banged clock |
| EPD DATA | 12 | **bidirectional**: output for writes, input for reads |
| EPD MS | 13 | master/slave select on FPC2 (H: master, L: slave) |
| I²C SCL / SDA | 17 / 18 | AXP2101, RTC, motion sensor, audio chips |
| RTC interrupt | 14 | alarm, wake-up source |
| KEY button | 1 | active low, user button |
| BOOT button | 0 | active low, download mode |
| PWR_OUT | 21 | power hold (check in the schematic) |
| AXP2101 IRQ | 38 | power chip interrupt |
| USB D− / D+ | 19 / 20 | native USB |

### Commands

| Task | Command |
|---|---|
| Build and flash | `cargo run` (runner: `espflash flash --monitor`) |
| Logs only | `espflash monitor` |
| Back up flash | `espflash read-flash 0 0x2000000 factory.bin` |
| Restore flash | `espflash write-bin 0 factory.bin` |
| Bonsai viewer | `cargo run --example viewer` in `libs/bonsai` |

### Links

- Board wiki: <https://docs.waveshare.com/ESP32-S3-ePaper-1.69-ER2>
- Waveshare examples, schematic, datasheets: <https://github.com/waveshareteam/ESP32-S3-ePaper-1.69-ER2>
  - Schematic: <https://github.com/waveshareteam/ESP32-S3-ePaper-1.69-ER2/blob/main/hardware/schematic/ESP32-S3-ePaper-1.69-ER2-Schematic.pdf>
  - Panel datasheet (Waveshare): <https://github.com/waveshareteam/ESP32-S3-ePaper-1.69-ER2/blob/main/hardware/datasheet/1.69inch-e-Paper-E-Datasheet.pdf>
- Panel datasheet (Good Display GDEH0169E01, panel HINK-T0169A01): <https://ecksteinimg.de/Photo/GD03081/GDEH0169E01-new.pdf>
- esp-hal: <https://github.com/esp-rs/esp-hal>
- embedded-graphics: <https://github.com/embedded-graphics/embedded-graphics>
- epdsi (possible future home of the driver): <https://github.com/melastmohican/epdsi>
- esp-rs-nix (the toolchain used by the Nix shell): <https://github.com/leighleighleigh/esp-rs-nix>

---

## 9. Open questions

Check these in the schematic or by testing:

- [ ] How does the board stay powered on battery? (AXP2101 + GPIO21 `PWR_OUT`)
- [ ] Is the PSRAM octal or quad? (Probably octal for an R8 chip; only matters if you use PSRAM.)
- [ ] What exactly is the e-paper controller chip? The panel is a **HINK-T0169A02** (label on the FPC1 ribbon), but neither datasheet names the controller. Good Display's GDEH0169E02 uses an IST7163; unconfirmed for this panel. Its commands look like the ED2208 family.
- [ ] What changed between HINK-T0169A01 (Good Display datasheet) and our A02? Waveshare's code targets the A02, so it stays the reference.
- [ ] What are the exact I²C addresses of the motion sensor and audio chips? (The bus scan in step 3 answers this.)

---

## 10. Optional extras

- Port the driver into epdsi (depending on the maintainer's answer)
- Wi-Fi time sync (NTP) instead of setting the clock by hand
- A date caption under the tree
- A battery indicator
- Favourite seeds saved in flash
- A 3D-printed stand
