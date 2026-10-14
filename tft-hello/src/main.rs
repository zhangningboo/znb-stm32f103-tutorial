#![no_std]   // 不使用标准库（嵌入式环境没有操作系统）
#![no_main]  // 不使用标准 main 函数（由 Embassy 异步运行时接管入口）

use embassy_executor::Spawner;
use embassy_stm32::{
    gpio::{Level, Output, Speed},
    spi::{Config as SpiConfig, Spi},
    time::Hertz,
};
use embassy_time::{Delay, Timer};
use embedded_graphics::{pixelcolor::Rgb565, prelude::*};
use embedded_hal::{
    delay::DelayNs,
    digital::{ErrorType, OutputPin},
};
use embedded_hal_bus::spi::ExclusiveDevice;
use panic_halt as _;
use st7735_lcd::{Orientation, ST7735};
use u8g2_fonts::{
    FontRenderer, fonts,
    types::{FontColor, HorizontalAlignment, VerticalPosition},
};

// 常见 1.44 英寸 ST7735 128×128 模块的显存偏移。
const X_OFFSET: u16 = 2;
const Y_OFFSET: u16 = 3;

// chinese3 是精简字库，修改文字前需确认字形存在（例如它不包含“猪”）。
const DISPLAY_TEXT: &str = "你好STM32!";

// 驱动 hard_reset 在释放 RST 后直接返回；等待屏幕完成内部复位再发命令。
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

    let dc = Output::new(p.PB7, Level::Low, Speed::VeryHigh);
    let rst = ResetPin(Output::new(p.PB8, Level::High, Speed::VeryHigh));
    let cs = Output::new(p.PB6, Level::High, Speed::VeryHigh);

    let mut config = SpiConfig::default(); // SPI mode 0
    config.frequency = Hertz(500_000);
    // 屏幕只接收数据，无需连接 MISO（PA6）。
    let spi = Spi::new_blocking_txonly(p.SPI1, p.PA5, p.PA7, config);
    // 将 SPI 总线封装为设备，每次传输自动拉低/拉高 CS。
    let spi = ExclusiveDevice::new(spi, cs, Delay).unwrap();
    let mut display = ST7735::new(spi, dc, rst, false, false, 128, 128);
    let mut delay = Delay;
    Timer::after_millis(300).await; // 等待屏幕供电稳定。
    display.init(&mut delay).unwrap();
    display.set_orientation(&Orientation::Portrait).unwrap();
    display.set_offset(X_OFFSET, Y_OFFSET);
    for color in [Rgb565::RED, Rgb565::GREEN, Rgb565::BLUE] {
        display.clear(color).unwrap();
        Timer::after_secs(1).await;
    }
    display.clear(Rgb565::BLACK).unwrap();

    let font = FontRenderer::new::<fonts::u8g2_font_wqy16_t_chinese3>();
    font.render_aligned(
        DISPLAY_TEXT,
        Point::new(64, 64),
        VerticalPosition::Center,
        HorizontalAlignment::Center,
        FontColor::Transparent(Rgb565::WHITE),
        &mut display,
    )
    .unwrap();

    // 保持画面，异步等待期间执行器可让 CPU 休眠。
    loop {
        Timer::after_secs(60).await;
    }
}
