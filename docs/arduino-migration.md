# Arduino to Rust

| Arduino | nucode |
|---|---|
| `void setup()` / `void loop()` | `#[nucode::main] async fn main(board: Board)` with a `loop {}` |
| `pinMode(LED_BUILTIN, OUTPUT)` | `let mut led = board.led;` (ownership proves nobody else drives it) |
| `digitalWrite(pin, HIGH)` | `led.on()` / `led.set(true)` (active level handled for you) |
| `digitalRead(button)` | `board.button.is_pressed()` |
| `attachInterrupt` | `board.button.wait_for_press().await` |
| `delay(500)` | `delay_ms(500).await` (other tasks keep running) |
| `millis()` | `Instant::now().as_millis()` |
| `Serial.print` | `board.uart.open(Config::default())` then `uart.write(b"...").await`, or `defmt::info!` over RTT |
| `Wire.begin()` | `board.i2c.open(twim::Config::default())` |
| `SPI.begin()` | `board.spi.open(spim::Config::default())` |
| `analogWrite` | `SimplePwm` (see `examples/pwm.rs`) |
| `analogRead` | `Saadc` (see `examples/adc.rs`) |
| `EEPROM` | `board.storage` (bounds-checked NOR flash window) |

## What changes

- **No globals.** A pin is a value you move. Passing `board.led` to a task means no other task can touch it.
- **Time never blocks.** `delay_ms().await` yields; use `embassy_time::block_for` only for busy-waits.
- **Tasks replace state machines.** Use `#[embassy_executor::task]` and a `Spawner` (`async fn main(board: Board, spawner: Spawner)`); see `examples/multitask.rs`.
- **Logging** is `defmt` over a debug probe, not a serial port.
- **Libraries** are crates. Anything implementing `embedded-hal` 1.x works (`embedded-hal-async` for async buses).
- The Arduino IDE flow becomes `cargo nucode build/flash`. Boards flash over UF2, DFU, drag-and-drop or SWD as documented per board.

The LED blink in both languages is in `benchmarks/arduino/blinky` and `examples/blinky.rs`; their measured sizes are in [`benchmarks.md`](benchmarks.md).
