# stm32n6-blinky

Bare-metal blinky for the **NUCLEO-N657X0-Q** (STM32N657, Cortex-M55) using only the
[stm32-rs](https://github.com/stm32-rs/stm32-rs) PAC (`stm32n6`) + `cortex-m-rt`.
No HAL, no Embassy.

Blinks the green user LED (**LD6 on PG0**, active-low).

## Board setup

- Connect USB-C to the **ST-LINK port (CN10)** — it powers the board and carries SWD.
- Boot jumpers for debugger load / RAM execution (**development boot**):
  - **JP1 (BOOT0): pins 1-2** → BOOT0 = 0 (don't care in this mode; BOOT1 has priority)
  - **JP2 (BOOT1): pins 2-3** → BOOT1 = 1 (development boot, opens the debug port)
- Power-cycle or reset the board after changing jumpers.

## Build

```sh
rustup target add thumbv8m.main-none-eabihf
cargo build --release
```

## Flash and run

With [probe-rs](https://probe.rs/docs/getting-started/installation/) installed
(`cargo install probe-rs-cli`), either:

```sh
cargo run --release          # uses the runner configured in .cargo/config.toml
# or
probe-rs run --chip STM32N657 target/thumbv8m.main-none-eabihf/release/stm32n6-blinky
```

The ELF is loaded into RAM and started; the LED toggles forever.

## Memory layout

The N657 has no internal flash. In development boot the debugger loads code straight
into **AXISRAM2**, so `memory.x` mirrors ST's own `STM32N657X0HXQ_AXISRAM2_fsbl.ld`:

| Region | Address | Contents |
| --- | --- | --- |
| FLASH | `0x34180400` (255K) | vector table + code |
| RAM | `0x341C0000` (256K) | data, bss, stack (top at `0x34200000`) |

Everything is RAM-only: **the program is lost on power cycle**. Booting standalone from
the external XSPI flash needs a signed FSBL image (`STM32_SigningTool`) and is a separate
project; for that, set both jumpers back to pins 1-2.

## Caveats

- RAM-loaded binaries on the N6 start with **PRIMASK = 1** (known probe-rs STM32N6 debug
  sequence behavior, probe-rs#4390). A polling blinky doesn't care, but before using
  interrupts, timers, USB, etc., unmask them first: `unsafe { cortex_m::interrupt::enable() }`.
- The delay is a busy loop; the blink rate depends on the CPU clock left by the boot ROM.
  Adjust the loop count in `src/main.rs` to taste.
- Peripheral singletons are obtained with `Peripherals::steal()` because the PAC's
  `critical-section` feature is disabled; fine for this single-threaded startup code.

## Board references

- User LEDs (from Zephyr's board dtsi): LD6 green = PG0, LD7 blue = PG8, LD5 red = PG10,
  all active-low. User button = PC13.
- ST user manual UM3417 (MB1940) and application note AN5967 for boot modes.
