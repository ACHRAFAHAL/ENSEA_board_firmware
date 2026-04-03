#![no_main]
#![no_std]

use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};

use tp3::bargraph::Bargraph;
use tp3::bsp_ensea::Board;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let _ = spawner;

    let p = embassy_stm32::init(embassy_stm32::Config::default());
    let board = Board::new(p);

    let mut bargraph = Bargraph::new(board.bargraph_pins.into_array());
    bargraph.set_range(10, 90);

    loop {
        for value in [10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90] {
            bargraph.set_value(value);
            info!("bargraph value = {}", value);
            Timer::after(Duration::from_millis(150)).await;
        }

        for value in [90, 85, 80, 75, 70, 65, 60, 55, 50, 45, 40, 35, 30, 25, 20, 15, 10] {
            bargraph.set_value(value);
            info!("bargraph value = {}", value);
            Timer::after(Duration::from_millis(150)).await;
        }
    }
}