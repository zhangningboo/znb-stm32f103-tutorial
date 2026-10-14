# TFT 显示中文

STM32F103C8T6 + 1.44 英寸 128×128 SPI TFT，在黑色背景中央显示白色“你好世界”。
使用 `u8g2-fonts` 的 `u8g2_font_wqy16_t_chinese3` 文泉驿中文子集字体。
修改 `src/main.rs` 的 `DISPLAY_TEXT` 可更换文字；该子集不包含所有汉字（例如“猪”），
遇到缺字会返回错误，本示例的 `unwrap()` 会使程序停机。
不要直接换成完整 GB2312 字库，它可能超过 STM32F103C8 的 64 KB Flash。
字体及其授权信息见 [u8g2-fonts 文档](https://docs.rs/u8g2-fonts/0.7.2/u8g2_fonts/)。
根据仓库图片及现有 TFT 示例，使用 ST7735 驱动；图片没有标明控制器型号，若商家资料给出的型号不同，需要更换驱动。

## 接线

断电后连接，按屏幕和板子的丝印找引脚，不要按照片方向数针脚。

| 屏幕丝印 | STM32 引脚 | 用途 |
| --- | --- | --- |
| VCC | 3.3V（3V3） | 电源 |
| GND | GND | 共地 |
| DI | PA7 | SPI1 MOSI |
| SC | PA5 | SPI1 SCK |
| CS | PB6 | 片选 |
| RS | PB7 | 数据/命令（DC） |
| RST | PB8 | 屏幕复位 |
| BLK | 3.3V（3V3） | 常亮背光 |

RS 是数据/命令引脚，RST 才是复位引脚。屏幕无需 MISO，PA6 留空。
使用 3.3V 供电和逻辑电平；BLK 接板子 3.3V 电源端。

## 编译和烧录

需要 Rust 的 `thumbv7m-none-eabi` 目标和 `cargo-flash`，通过 J-Link 或 ST-Link 的
SWDIO、SWCLK、GND 连接开发板（按板上丝印连接）。开发板需供电。

```sh
rustup target add thumbv7m-none-eabi
cd tft-hello
cargo build --release
cargo flash --chip STM32F103C8 --release
```

上电或复位后先依次显示红、绿、蓝各一秒，再显示“你好STM32!”。烧录后若白屏，按板子的 RST 键。
SPI 使用 500 kHz，并在释放屏幕复位后等待 150 ms。
程序在初始化或 SPI 传输出错时停机，方便调试。

## 排查显示问题

- 背光不亮：检查 BLK、3.3V 和 GND。
- 背光亮但无文字：检查 DI/SC 是否接反，RS/RST 是否接反，以及 CS 接线和屏幕控制器型号。
- 画面偏移或边缘有杂色：本例使用常见 128×128 模块的 `(2, 3)` 偏移，按模块资料调整 `src/main.rs` 的 `X_OFFSET`、`Y_OFFSET`，某些模块需要 `(0, 0)`。
- 色彩或黑白颠倒：按模块资料调整 `ST7735::new` 的 `rgb`、`inverted` 参数（当前为 `false, false`）。

驱动接口参考：[st7735-lcd 0.10 文档](https://docs.rs/st7735-lcd/0.10.0/st7735_lcd/struct.ST7735.html)。
