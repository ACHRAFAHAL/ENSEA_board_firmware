//! BSP - Nucleo-64 L476RG
//!
//! This file centralizes every peripheral-pin association from the board.


use embassy_stm32::gpio::AnyPin;
use embassy_stm32::Peri;

pub struct BargraphPins<'d> {
    pub led7_pb5: Peri<'d, AnyPin>,
    pub led6_pb14: Peri<'d, AnyPin>,
    pub led5_pb4: Peri<'d, AnyPin>,
    pub led4_pb15: Peri<'d, AnyPin>,
    pub led3_pb1: Peri<'d, AnyPin>,
    pub led2_pa8: Peri<'d, AnyPin>,
    pub led1_pb2: Peri<'d, AnyPin>,
    pub led0_pc7: Peri<'d, AnyPin>,
}

impl<'d> BargraphPins<'d> {
    #[must_use]
    pub fn into_array(self) -> [Peri<'d, AnyPin>; 8] {
        [
            self.led0_pc7,
            self.led1_pb2,
            self.led2_pa8,
            self.led3_pb1,
            self.led4_pb15,
            self.led5_pb4,
            self.led6_pb14,
            self.led7_pb5,
        ]
    }
}


pub struct GpsPins<'d> {
    pub gps_enn_pb13: Peri<'d, AnyPin>,
}

pub struct GpioOutputPins<'d> {
    pub ld2_pa5: Peri<'d, AnyPin>,
}

pub struct GpioInputPins<'d> {
    pub b1_pc13: Peri<'d, AnyPin>,
}

pub struct GamepadPins<'d> {
    pub btn_top_pc8: Peri<'d, AnyPin>,
    pub btn_bottom_pb11: Peri<'d, AnyPin>,
    pub btn_right_pc9: Peri<'d, AnyPin>,
    pub btn_left_pc6: Peri<'d, AnyPin>,
    pub btn_center_pc5: Peri<'d, AnyPin>,
}

impl<'d> GamepadPins<'d> {
    #[must_use]
    pub fn into_array(self) -> [Peri<'d, AnyPin>; 5] {
        [
            self.btn_top_pc8,
            self.btn_bottom_pb11,
            self.btn_right_pc9,
            self.btn_left_pc6,
            self.btn_center_pc5,
        ]
    }
}

pub struct MagnetometerPins<'d> {
    pub status_pc1: Peri<'d, AnyPin>,
    pub int_pb0: Peri<'d, AnyPin>,
}

pub struct RotaryEncoderPins<'d> {
    pub enc_btn_pa15: Peri<'d, AnyPin>,
    pub enc_a_pa0: Peri<'d, AnyPin>,
    pub enc_b_pa1: Peri<'d, AnyPin>,
}

pub struct StepperPins<'d> {
    pub dir_pa7: Peri<'d, AnyPin>,
    pub ms1_pa11: Peri<'d, AnyPin>,
    pub ms2_pb12: Peri<'d, AnyPin>,
    pub enn_pa12: Peri<'d, AnyPin>,
    pub stp_pa6: Peri<'d, AnyPin>,
}

pub struct Usart1Pins<'d> {
    pub tx_pa9: Peri<'d, AnyPin>,
    pub rx_pa10: Peri<'d, AnyPin>,
}

pub struct Usart2Pins<'d> {
    pub tx_pa2: Peri<'d, AnyPin>,
    pub rx_pa3: Peri<'d, AnyPin>,
}

pub struct Spi2Pins<'d> {
    pub sck_pb10: Peri<'d, AnyPin>,
    pub mosi_pc3: Peri<'d, AnyPin>,
    pub miso_pc2: Peri<'d, AnyPin>,
    pub cs_pc0: Peri<'d, AnyPin>,
}

pub struct I2c1Pins<'d> {
    pub scl_pb6: Peri<'d, AnyPin>,
    pub sda_pb7: Peri<'d, AnyPin>,
}

pub struct ExpansionConnectorPins<'d> {
    pub pc10: Peri<'d, AnyPin>,
    pub pc11: Peri<'d, AnyPin>,
    pub pc12: Peri<'d, AnyPin>,
    pub pb8: Peri<'d, AnyPin>,
    pub pb9: Peri<'d, AnyPin>,
    pub pd2: Peri<'d, AnyPin>,
}

pub struct Board<'d> {
    pub bargraph_pins: BargraphPins<'d>,
    pub gamepad_pins: GamepadPins<'d>,

    _phantom: core::marker::PhantomData<&'d ()>,
}

impl Board<'_> {
    #[must_use]
    pub fn new(p: embassy_stm32::Peripherals) -> Self {
        Self {
            bargraph_pins: BargraphPins {
                led7_pb5:  p.PB5.into(),
                led6_pb14: p.PB14.into(),
                led5_pb4:  p.PB4.into(),
                led4_pb15: p.PB15.into(),
                led3_pb1:  p.PB1.into(),
                led2_pa8:  p.PA8.into(),
                led1_pb2:  p.PB2.into(),
                led0_pc7:  p.PC7.into(),
            },
            gamepad_pins: GamepadPins {
                btn_top_pc8: p.PC8.into(),
                btn_bottom_pb11: p.PB11.into(),
                btn_right_pc9: p.PC9.into(),
                btn_left_pc6: p.PC6.into(),
                btn_center_pc5: p.PC5.into(),
            },
            _phantom: core::marker::PhantomData,
        }
    }
}
