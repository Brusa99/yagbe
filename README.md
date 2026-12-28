# YAGBE - Yet Another Game Boy Emulator

A Game Boy emulator written in Rust.

## Features

### Hardware emulation

- Cpu
- PPU and LCD rendering
- Memory banking controllers (MB1, MBC2 and MBC3)
- Timer
- Audio

_This project targets the original Game Boy (DMG). Game Boy Color (CGB) emulation is not supported._

### Emulator features

- Save/load emulation states
- Emulation speed control
- Audio volume control

## Platform Support

Only tested on GNU/Linux with Wayland.

Other platforms may work but have not been verified. 

## Getting Started

### Requirements

- Rust toolchain

### Running

```shell
cargo run --release
```

You can preload a rom and set emulation speed with command line arguments

```shell
cargo run --release -- <path/to/rom>
```

More information can be found with the `help` command

```shell
cargo run --release -- --help
```

## Controls

| Keyboard    | Emulator |
|-------------|----------|
| Z| B        |
| X| A        |
| Enter| Start    |
| Right Shift| Select   |
| Arrow Up| Up       |
| Arrow Down| Down     |
| Arrow Left| Left     |
| Arrow Right| Right    |

## Tests

Test ROMs are not included in this repository.
Refer to the respective projects for instructions on obtaining them.

| Test Name                        | Status |                                         Errors |
|:---------------------------------|:------:|-----------------------------------------------:|
| **Blargg CPU instr**|   ✅   |                                                |
| **Blargg CPU timing**|   ✅   |                                                |
| **Blargg mem timing**|   ✅   |                                                |
| **Blargg mem timing 2**|   ✅   |                                                |
| **Blargg interrupt time**|  ✅*   | *ROM fails because of missing CGB double speed |
| **Blargg Halt bug**|   ❌   |                                                |
| **Blargg OAM bug**|   ❌   |   1 [02], 2 [02], 4 [03], 5[02], 7 [01], 8[02] |
| **Blargg DMG sound**|   ❌   |   panic |
| **DMG ACID2**|   ✅   |                                                |
| **Mooneye sprite priority**|   ✅   |                                                |

### Mooneye acceptance tests

| Group      | Passed | Failing Tests                                                      |
|:-----------|:------:|:-------------------------------------------------------------------|
| common     |  26/31   | <sub>boot_hwio-dmgABCmgb, if_ie_registers, oam_dma_start, rapid_di_ei, rst_timing</sub>|
| bits       |  2/3   | <sub>unused_hwio-GS</sub>                                          |
| instr      |  1/1   | ✅                                                                 |
| interrupts |  0/1   | <sub>ie_push</sub>                                                 |
| oam_dma    |  2/3   | <sub>sources-GS</sub>                                              |
| ppu        |  0/12  | all                                                                |
| serial     |  0/1   | <sub>boot_sclk_align-dmgABCmgb</sub>                               |
| timer      | 10/13  | <sub>rapid_toggle, tima_write_reloading, tma_write_reloading</sub> |

## References

- [Pan Docs](https://gbdev.io/pandocs/)
- [Game Boy complete technical reference](https://gekkio.fi/files/gb-docs/gbctr.pdf)
- [Game Boy Opcodes](https://www.pastraiser.com/cpu/gameboy/gameboy_opcodes.html)

## License

This project is licensed under the **GNU General Public License v3.0 or later**.
See [LICENSE](LICENSE) for details.