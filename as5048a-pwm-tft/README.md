# AS5048A PWM 角度显示

在 STM32F103C8T6 上使用 Rust 的定时器输入捕获读取 AS5048A 的 PWM 输出，并将角度实时显示在 1.44 英寸 128×128 ST7735 SPI TFT 上。

本项目独立于 SPI 版本。TFT 使用 SPI1，AS5048A 的 PWM 输出使用 TIM3_CH1 输入捕获。程序同时测量 PWM 周期和高电平宽度，减少 AS5048A 内部 PWM 时钟误差对角度换算的影响。

## 接线

断电后连接，并以模块丝印为准确认针脚。

### TFT

| 屏幕丝印 | STM32 引脚 | 用途 |
| --- | --- | --- |
| VCC | 3.3V | 电源 |
| GND | GND | 共地 |
| DI | PA7 | SPI1 MOSI |
| SC | PA5 | SPI1 SCK |
| CS | PB6 | TFT 片选 |
| RS | PB7 | 数据/命令 |
| RST | PB8 | 复位 |
| BLK | 3.3V | 背光常亮 |

### AS5048A PWM

| 编码器引脚 | STM32 引脚 | 用途 |
| --- | --- | --- |
| PWM | PA6 | TIM3_CH1 输入捕获 |
| GND | GND | 共地 |
| VDD5V/VDD3V | 按模块资料供电 | 传感器电源 |

SPI 版本使用的 CLK、MOSI、MISO、CSn 在本项目中不需要连接。AS5048A 的 PWM 输出电平参考其供电设计。裸芯片使用 5V 供电时，确认 PWM 输出不会超过 STM32 GPIO 的 3.3V 输入范围，必要时增加电平转换。

## PWM 换算

AS5048A 的 PWM 典型频率为 1 kHz，一个周期包含 4119 个内部时钟。高电平由固定的 16 个时钟和 0 到 4095 个角度时钟组成。程序使用下面的关系式换算角度位置。

```text
position = high_ticks * 4119 / period_ticks - 16
angle = position * 360 / 4096
```

程序还检查周期、高电平范围和传感器错误波形。正常角度显示范围为 0 到 359.91 度，刷新周期约 100 ms。

## 编译和烧录

```sh
rustup target add thumbv7m-none-eabi
cd as5048a-pwm-tft
cargo build --release
cargo flash --chip STM32F103C8 --release
```

## 排查

- 持续显示 `PWM no signal` 时，检查 PA6、共地、传感器供电和模块是否确实引出了 PWM 脚。
- 持续显示 `PWM sensor error` 时，检查磁铁安装、磁铁气隙、传感器方向和供电。
- TFT 使用 PA5、PA7、PB6、PB7、PB8，PA6 专用于 PWM 输入捕获，不能再接 TFT 的 MISO。

PWM 时序和 4119、16、4095 这些参数依据 [ams OSRAM AS5048A 数据手册](https://look.ams-osram.com/m/287d7ad97d1ca22e/original/AS5048-DS000298%20Datasheet)。
