#![no_std]
#![no_main]

use core::{fmt::Write, marker::PhantomData};

use embassy_executor::Spawner;
use embassy_stm32::{
    gpio::{Level, Output, Speed},
    spi::{Config as SpiConfig, MODE_0, MODE_1, Spi},
    time::Hertz,
};
use embassy_time::{Delay, Timer};
use embedded_graphics::{
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
};
use embedded_hal::{
    delay::DelayNs,
    digital::{ErrorType, OutputPin},
    spi::SpiDevice,
};
use embedded_hal_bus::spi::ExclusiveDevice;
use heapless::String;
use panic_halt as _;
use st7735_lcd::{Orientation, ST7735};
use u8g2_fonts::{
    FontRenderer, fonts,
    types::{FontColor, HorizontalAlignment, VerticalPosition},
};

const DISPLAY_WIDTH: u16 = 128;
const DISPLAY_HEIGHT: u16 = 128;
const X_OFFSET: u16 = 2;
const Y_OFFSET: u16 = 3;

/// AS5048A's 16-bit SPI register interface.
///
/// A read command is sent in one CS-low frame. The response is returned by a
/// second frame, so `read_angle` deliberately uses two SPI transactions.
struct As5048a<SPI> {
    spi: SPI,
    _word_type: PhantomData<u16>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EncoderError<E> {
    Spi(E),
    Parity,
    Sensor,
}

impl<SPI> As5048a<SPI>
where
    SPI: SpiDevice<u16>,
{
    const ANGLE_REGISTER: u16 = 0x3FFF;

    fn new(spi: SPI) -> Self {
        Self {
            spi,
            _word_type: PhantomData,
        }
    }

    fn read_angle(&mut self) -> Result<u16, EncoderError<SPI::Error>> {
        let command = Self::read_command(Self::ANGLE_REGISTER);
        self.spi.write(&[command]).map_err(EncoderError::Spi)?;

        let mut response = [0u16];
        self.spi
            .transfer_in_place(&mut response)
            .map_err(EncoderError::Spi)?;

        let frame = response[0];
        if !has_even_parity(frame) {
            return Err(EncoderError::Parity);
        }
        if frame & 0x4000 != 0 {
            return Err(EncoderError::Sensor);
        }

        Ok(frame & 0x3FFF)
    }

    fn read_command(register: u16) -> u16 {
        let command = 0x4000 | (register & 0x3FFF);
        command | (((command.count_ones() & 1) as u16) << 15)
    }
}

fn has_even_parity(value: u16) -> bool {
    value.count_ones() % 2 == 0
}

// The ST7735 driver releases RST and immediately continues. Waiting here gives
// the display controller time to finish its internal reset sequence.
struct ResetPin(Output<'static>);

impl ErrorType for ResetPin {
    type Error = core::convert::Infallible;
}

impl OutputPin for ResetPin {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.0.set_low();
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.0.set_high();
        Delay.delay_ms(150);
        Ok(())
    }
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    // TFT on SPI1, mode 0. The TFT is write-only, but using the full SPI1
    // peripheral leaves the pins available if the display module needs MISO.
    let display_dc = Output::new(p.PB7, Level::Low, Speed::VeryHigh);
    let display_rst = ResetPin(Output::new(p.PB8, Level::High, Speed::VeryHigh));
    let display_cs = Output::new(p.PB6, Level::High, Speed::VeryHigh);
    let mut display_config = SpiConfig::default();
    display_config.mode = MODE_0;
    display_config.frequency = Hertz(500_000);
    let display_spi = Spi::new_blocking(p.SPI1, p.PA5, p.PA7, p.PA6, display_config);
    let display_spi = ExclusiveDevice::new(display_spi, display_cs, Delay).unwrap();
    let mut display = ST7735::new(
        display_spi,
        display_dc,
        display_rst,
        false,
        false,
        DISPLAY_WIDTH as u32,
        DISPLAY_HEIGHT as u32,
    );

    // AS5048A on SPI2, mode 1. Keeping it on a second peripheral avoids
    // changing SPI mode while the TFT device is being driven.
    let encoder_cs = Output::new(p.PB12, Level::High, Speed::VeryHigh);
    let mut encoder_config = SpiConfig::default();
    encoder_config.mode = MODE_1;
    encoder_config.frequency = Hertz(1_000_000);
    let encoder_spi = Spi::new_blocking(p.SPI2, p.PB13, p.PB15, p.PB14, encoder_config);
    let encoder_spi = ExclusiveDevice::new(encoder_spi, encoder_cs, Delay).unwrap();
    let mut encoder = As5048a::new(encoder_spi);

    let mut delay = Delay;
    Timer::after_millis(300).await;
    display.init(&mut delay).unwrap();
    display.set_orientation(&Orientation::Portrait).unwrap();
    display.set_offset(X_OFFSET, Y_OFFSET);
    display.clear(Rgb565::BLACK).unwrap();

    let font = FontRenderer::new::<fonts::u8g2_font_6x10_tf>();
    let mut text: String<32> = String::new();

    loop {
        text.clear();
        match encoder.read_angle() {
            Ok(raw) => {
                let hundredths = (raw as u32 * 36_000) / 16_384;
                let _ = write!(
                    text,
                    "Angle {:>3}.{:02} deg",
                    hundredths / 100,
                    hundredths % 100
                );
            }
            Err(EncoderError::Parity) => {
                let _ = text.push_str("Encoder parity error");
            }
            Err(EncoderError::Sensor) => {
                let _ = text.push_str("Encoder sensor error");
            }
            Err(EncoderError::Spi(_)) => {
                let _ = text.push_str("Encoder SPI error");
            }
        }

        Rectangle::new(Point::new(0, 48), Size::new(DISPLAY_WIDTH as u32, 32))
            .into_styled(PrimitiveStyle::with_fill(Rgb565::BLACK))
            .draw(&mut display)
            .unwrap();
        font.render_aligned(
            text.as_str(),
            Point::new(64, 64),
            VerticalPosition::Center,
            HorizontalAlignment::Center,
            FontColor::Transparent(Rgb565::WHITE),
            &mut display,
        )
        .unwrap();

        Timer::after_millis(100).await;
    }
}
