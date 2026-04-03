//! Gamepad driver.
use core::convert::TryFrom;
use embassy_stm32::gpio::{AnyPin, Input, Level, Pull};
use embassy_stm32::Peri;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Button {
    Top,
    Bottom,
    Right,
    Left,
    Center,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GamepadState {
    pub top: bool,
    pub bottom: bool,
    pub right: bool,
    pub left: bool,
    pub center: bool,
}

pub struct Gamepad<'d> {
    top: Input<'d>,
    bottom: Input<'d>,
    right: Input<'d>,
    left: Input<'d>,
    center: Input<'d>,
}

impl<'d> Gamepad<'d> {
    #[must_use]
    pub fn new(pins: [Peri<'d, AnyPin>; 5]) -> Self {
        Self::new_with_pull(pins, Pull::Up)
    }

    #[must_use]
    pub fn new_with_pull(pins: [Peri<'d, AnyPin>; 5], pull: Pull) -> Self {
        let [top, bottom, right, left, center] = pins;

        Self {
            top: Input::new(top, pull),
            bottom: Input::new(bottom, pull),
            right: Input::new(right, pull),
            left: Input::new(left, pull),
            center: Input::new(center, pull),
        }
    }

    #[must_use]
    pub fn is_pressed(&self, button: Button) -> bool {
        match button {
            Button::Top => self.top.is_low(),
            Button::Bottom => self.bottom.is_low(),
            Button::Right => self.right.is_low(),
            Button::Left => self.left.is_low(),
            Button::Center => self.center.is_low(),
        }
    }

    #[must_use]
    pub fn poll(&self) -> GamepadState {
        GamepadState {
            top: self.is_pressed(Button::Top),
            bottom: self.is_pressed(Button::Bottom),
            right: self.is_pressed(Button::Right),
            left: self.is_pressed(Button::Left),
            center: self.is_pressed(Button::Center),
        }
    }

    #[must_use]
    pub fn button_level(&self, button: Button) -> Level {
        if self.is_pressed(button) {
            Level::Low
        } else {
            Level::High
        }
    }
}

impl Button {
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Button::Top => 0,
            Button::Bottom => 1,
            Button::Right => 2,
            Button::Left => 3,
            Button::Center => 4,
        }
    }
}

impl TryFrom<usize> for Button {
    type Error = ();

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Button::Top),
            1 => Ok(Button::Bottom),
            2 => Ok(Button::Right),
            3 => Ok(Button::Left),
            4 => Ok(Button::Center),
            _ => Err(()),
        }
    }
}
