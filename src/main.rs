
use esp_idf_hal::prelude::*;
use esp_idf_hal::gpio::*;
use esp_idf_hal::i2s::*;
use esp_idf_sys as _; // cần để liên kết syscalls
use minimp3::{Decoder, Frame};
use std::panic;


fn main() -> ! {
    panic::set_hook(Box::new(|info| {
        println!("Panic: {:?}", info);
    }));

    let peripherals = Peripherals::take().unwrap();
    let pins = peripherals.pins;

    let button = PinDriver::input(pins.gpio12).unwrap();

    let i2s_config = I2sConfig::new().sample_rate(16_000.hz()).mono();
    let i2s = I2sDriver::new(
        peripherals.i2s0,
        i2s_config,
        pins.gpio6, // BCLK
        pins.gpio8, // WS
        pins.gpio7, // DOUT
        None,
    ).unwrap();

    loop {
        if button.is_low().unwrap() {
            play_mp3(&i2s, include_bytes!("../otp.mp3"));
        }
    }
}

fn play_mp3(i2s: &I2sDriver<I2sTx>, data: &[u8]) {
    let mut decoder = Decoder::new(data);

    while let Ok(Frame { data: samples, .. }) = decoder.next_frame() {
        for chunk in samples.chunks(1024) {
            i2s.write(chunk, 1000).unwrap();
        }
    }
}
