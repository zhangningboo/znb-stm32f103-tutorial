# AS5048A 角度显示

在 STM32F103C8T6 上使用 Rust 读取 AS5048A 14 位磁编码器，并将角度实时显示在 1.44 英寸 128×128 ST7735 SPI TFT 上。

工程使用 SPI1 驱动 TFT，使用 SPI2 驱动 AS5048A。这样两个外设可以分别使用 TFT 的 SPI mode 0 和 AS5048A 的 SPI mode 1，不需要在共享总线上动态切换模式。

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

TFT 不使用 MISO，PA6 可以留空。

### AS5048A

| 编码器引脚 | STM32 引脚 | 用途 |
| --- | --- | --- |
| VDD5V/VDD3V | 按模块资料供电 | 传感器电源 |
| GND | GND | 共地 |
| CLK/SCL | PB13 | SPI2 SCK |
| MOSI/SDA | PB15 | SPI2 MOSI |
| MISO | PB14 | SPI2 MISO |
| CSn | PB12 | 编码器片选 |

AS5048A 的 VDD3V、VDD5V 连接方式取决于模块的供电设计。裸芯片使用 3.3V 时按数据手册连接，使用 5V 时不要把 5V 信号直接接到 STM32 的 3.3V GPIO，需确认模块已有电平转换。

## 协议实现

程序以 MSB first、SPI mode 1、1 MHz 读取角度寄存器 `0x3FFF`。AS5048A 的读命令和响应各占一个 16 位 CSn 帧，响应比命令延后一帧。代码检查响应偶校验和 bit14 错误标志，再把 14 位原始值换算成百分之一度显示。

## 编译和烧录

```sh
rustup target add thumbv7m-none-eabi
cd as5048a-tft
cargo build --release
cargo flash --chip STM32F103C8 --release
```

上电后屏幕会显示 `Angle xxx.xx deg`，刷新周期约 100 ms。

## 注意事项

- 先确认磁铁型号、轴向、气隙和编码器模块供电满足模块资料要求，屏幕显示只能证明软件读到了一个 SPI 响应。
- 如果持续显示 `Encoder parity error` 或 `Encoder SPI error`，优先检查 PB12 片选、PB13/PB14/PB15 接线、共地、SPI mode 以及 AS5048A 的供电。
- 角度读数是 0 到 359.99 度的绝对位置，磁铁转过零点时会回绕。
