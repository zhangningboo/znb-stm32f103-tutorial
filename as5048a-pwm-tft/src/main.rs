#![no_std]
#![no_main]

use core::fmt::Write;

use embassy_executor::Spawner;
use embassy_stm32::{
    gpio::{Level, Output, Pull, Speed},
    spi::{Config as SpiConfig, MODE_0, Spi},
    time::Hertz,
    timer::pwm_input::PwmInput,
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

// AS5048A PWM timing from the datasheet. The waveform contains 16 fixed
// high-time clocks, 4095 angle clocks, and 8 low-time clocks.
const PWM_PERIOD_CLOCKS: u32 = 4_119;
const PWM_FIXED_HIGH_CLOCKS: u32 = 16;
const PWM_MAX_POSITION: u32 = 4_095;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PwmError {
    NoSignal,
    Sensor,
}

/// Converts the measured PWM period and high time into a 12-bit angle value.
/// Measuring both values removes the AS5048A internal PWM oscillator tolerance.
fn pwm_to_position(period_ticks: u32, high_ticks: u32) -> Result<u16, PwmError> {
    if period_ticks == 0 || high_ticks > period_ticks {
        return Err(PwmError::NoSignal);
    }

    // A healthy zero-degree frame is 16 high clocks. An error frame has its
    // four-clock Error_n section low, so its high time is shorter than 16.
    if high_ticks < PWM_FIXED_HIGH_CLOCKS {
        return Err(PwmError::Sensor);
    }

    let scaled_high = (high_ticks as u64 * PWM_PERIOD_CLOCKS as u64) / period_ticks as u64;
    let position = scaled_high.saturating_sub(PWM_FIXED_HIGH_CLOCKS as u64);
    if position > PWM_MAX_POSITION as u64 {
        return Err(PwmError::NoSignal);
    }

    Ok(position as u16)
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

    // TFT on SPI1 mode 0. PA6 is left free for TIM3_CH1 PWM capture.
    let display_dc = Output::new(p.PB7, Level::Low, Speed::VeryHigh);
    let display_rst = ResetPin(Output::new(p.PB8, Level::High, Speed::VeryHigh));
    let display_cs = Output::new(p.PB6, Level::High, Speed::VeryHigh);
    let mut display_config = SpiConfig::default();
    display_config.mode = MODE_0;
    display_config.frequency = Hertz(500_000);
    let display_spi = Spi::new_blocking_txonly(p.SPI1, p.PA5, p.PA7, display_config);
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

    // AS5048A PWM output on TIM3_CH1 / PA6. TIM3 is separate from the
    // Embassy time-driver timer selected by time-driver-any on this chip.
    let mut pwm = PwmInput::new_ch1(p.TIM3, p.PA6, Pull::None, Hertz(1_000_000));
    pwm.enable();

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
        let period_ticks = pwm.get_period_ticks();
        let high_ticks = pwm.get_width_ticks();
        match pwm_to_position(period_ticks, high_ticks) {
            Ok(position) => {
                let hundredths = (position as u32 * 36_000) / 4_096;
                let _ = write!(
                    text,
                    "Angle {:>3}.{:02} deg",
                    hundredths / 100,
                    hundredths % 100
                );
            }
            Err(PwmError::Sensor) => {
                let _ = text.push_str("PWM sensor error");
            }
            Err(PwmError::NoSignal) => {
                let _ = text.push_str("PWM no signal");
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
