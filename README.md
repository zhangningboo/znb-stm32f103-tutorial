### 示例

- [TFT 显示 Hello](tft-hello/README.md)：STM32F103C8 + 1.44 英寸 128×128 SPI 屏幕，包含接线与烧录说明。

### 烧录
```shell
$ cargo build --release --target thumbv7m-none-eabi
$ cargo flash --chip stm32f103C8 --release --target thumbv7m-none-eabi
```
