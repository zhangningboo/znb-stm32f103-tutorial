### 示例

- [TFT 显示 Hello](tft-hello/README.md)：STM32F103C8 + 1.44 英寸 128×128 SPI 屏幕，包含接线与烧录说明。
- [AS5048A 角度显示](as5048a-tft/README.md)：Rust 读取 AS5048A 磁编码器并在 TFT 上显示角度。
- [AS5048A PWM 角度显示](as5048a-pwm-tft/README.md)：使用 STM32 定时器输入捕获读取 AS5048A PWM 并在 TFT 上显示角度。

### 烧录
```shell
$ cargo build --release --target thumbv7m-none-eabi
$ cargo flash --chip stm32f103C8 --release --target thumbv7m-none-eabi
```
