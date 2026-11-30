# Driver development

Write drivers against `embedded-hal` 1.x and `embedded-hal-async`, not against `nucode`. A driver generic over `I2c`/`SpiDevice` then works on every NUCODE board, on other vendors' boards, and in host tests with mocks.

```rust
pub struct Lsm6ds3<I2C> { i2c: I2C, address: u8 }

impl<I2C: embedded_hal_async::i2c::I2c> Lsm6ds3<I2C> {
    pub async fn who_am_i(&mut self) -> Result<u8, I2C::Error> {
        let mut id = [0];
        self.i2c.write_read(self.address, &[0x0F], &mut id).await?;
        Ok(id[0])
    }
}
```

On a board, `board.i2c.open(..)` returns an Embassy `Twim` that implements these traits.

Guidelines:

1. Before writing a driver, search crates.io for an existing `embedded-hal` 1.x driver and use it. `examples/sensor_imu.rs` talks to the NU-IMU's LSM6DS3TR by raw register reads because no driver was vetted yet; replace it with a crate once one is chosen.
2. Test with a mock bus (see the mock pins in `crates/nucode-core/src/lib.rs`).
3. Keep drivers `#![no_std]`, no allocation, no board-specific constants.
4. Prefer contributing fixes upstream over forking; record candidates in [`upstream-support.md`](upstream-support.md).
