#![no_main]
#![no_std]

use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};

use tp3::bsp_ensea::Board;
use tp3::gamepad::Gamepad;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let _ = spawner;

    let p = embassy_stm32::init(embassy_stm32::Config::default());
    let board = Board::new(p);
    let gamepad = Gamepad::new(board.gamepad_pins.into_array());

    loop {
        let state = gamepad.poll();
        info!(
            "gamepad top={} bottom={} right={} left={} center={}",
            state.top,
            state.bottom,
            state.right,
            state.left,
            state.center,
        );
        Timer::after(Duration::from_millis(100)).await;
    }
}
