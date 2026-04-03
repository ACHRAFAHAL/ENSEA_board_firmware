//! Driver for an N-LED bargraph.
use embassy_stm32::gpio::{AnyPin, Level, Output, Speed};
use embassy_stm32::Peri;
use core::convert::TryFrom;

pub struct Bargraph<'d, const N: usize> {
    leds: [Output<'d>; N],
    min: i32,
    max: i32,
}

impl<'d, const N: usize> Bargraph<'d, N> {
    #[must_use]
    pub fn new(pins: [Peri<'d, AnyPin>; N]) -> Self {
        let leds = pins.map(|pin| Output::new(pin, Level::Low, Speed::Low));

        Self {
            leds,
            min: 0,
            max: i32::try_from(N).unwrap_or(i32::MAX),
        }
    }

    pub fn set_range(&mut self, min: i32, max: i32) {
        self.min = min;
        self.max = if max > min { max } else { min.saturating_add(1) };
    }

    pub fn set_value(&mut self, value: i32) {
        let leds_on = self.value_to_led_count(value);

        for (index, led) in self.leds.iter_mut().enumerate() {
            if index < leds_on {
                led.set_high();
            } else {
                led.set_low();
            }
        }
    }

    fn value_to_led_count(&self, value: i32) -> usize {
        if self.max <= self.min {
            return 0;
        }

        if value <= self.min {
            return 0;
        }

        if value >= self.max {
            return N;
        }

        let span = u64::try_from(self.max.saturating_sub(self.min)).unwrap_or(0);
        if span == 0 {
            return 0;
        }

        let offset = u64::try_from(value.saturating_sub(self.min)).unwrap_or(0);
        let led_count = offset.saturating_mul(u64::try_from(N).unwrap_or(u64::MAX));
        let count = led_count.checked_div(span).unwrap_or(0);

        usize::try_from(count).unwrap_or(N).min(N)
    }
}