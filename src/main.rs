mod c8;
mod instr;

use minifb::{Key, Window, WindowOptions};

use std::{
    fs::File,
    io::Read,
    num::ParseIntError,
    path::PathBuf,
    thread::sleep,
    time::{Duration, Instant},
    u32,
};

use c8::C8;

/*
    Roms:
    https://github.com/kripod/chip8-roms/tree/master?tab=readme-ov-file


    -- Registers --
    CHIP-8 has 16 8-bit data registers named V0 to VF. The VF register doubles as a flag for some instructions;
    thus, it should be avoided. In an addition operation, VF is the carry flag, while in subtraction,
    it is the "no borrow" flag. In the draw instruction VF is set upon pixel collision.

    The address register, which is named I, is 12 bits wide and is used with several opcodes that involve memory operations.


    -- Stack --
    The stack is only used to store return addresses when subroutines are called. The original RCA 1802 version
    allocated 48 bytes for up to 12 levels of nesting;[21] modern implementations usually have more.


    -- Timers --
    CHIP-8 has two timers. They both count down at 60 hertz, until they reach 0.
    * Delay timer: This timer is intended to be used for timing the events of games. Its value can be set and read.
    * Sound timer: This timer is used for sound effects. When its value is nonzero, a beeping sound is made. Its value can only be set.
*/

/*
    Implementation:

    fetch-decode-execute cycle:
    The ROM file contains raw machine code bytes, not decoded instructions. The VM stores these bytes directly
    in memory and only interprets them when the program counter reaches them.

    - Load instructions to the memory
    - Loop with ticks
    - Fetch and decode instructions on each tick
    - Execute instruction
    - Graphics
*/

const REFRESH_RATE: usize = 60;

const WIDTH: usize = 640;
const HEIGHT: usize = 360;

fn main() {
    let bin: Vec<_> = File::open("./roms/ibm-logo1.ch8")
        .unwrap()
        .bytes()
        .collect::<Result<_, _>>()
        .unwrap();

    // for b in &bin {
    //     println!("raw: {}", b);
    //     println!("hex: {:x}", b);
    //     println!("-------");
    // }

    let mut c8 = C8::new();
    c8.load(&bin);

    let mut last_tick = Instant::now();
    let now = Instant::now();

    let delay = 100;
    // let delay = 50;

    // c8.tick();

    // 0010_1011 -> 0x2B
    // 0010_1011 >> 7 -> 0000_0000
    // 0010_1011 >> 6 -> 0000_0000
    // 0010_1011 >> 5 -> 0000_0001
    // 0010_1011 >> 4 -> 0000_0010
    // ...

    let byte = 0x2B as u8;

    for col in 0..8 {
        let shift = 7 - col;
        let val = byte >> shift;

        dbg!(val);
    }

    // loop {
    //     c8.tick();
    //     // TODO -> standard speed of around 700 CHIP-8 instructions per second
    //     sleep(Duration::from_millis(delay));
    // }

    /* -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- */

    // let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    // let mut window = Window::new(
    //     "Test - ESC to exit",
    //     WIDTH,
    //     HEIGHT,
    //     WindowOptions::default(),
    // )
    // .unwrap_or_else(|e| {
    //     panic!("{}", e);
    // });

    // // Limit to max ~60 fps update rate
    // window.set_target_fps(60);

    // while window.is_open() && !window.is_key_down(Key::Escape) {
    //     for i in buffer.iter_mut() {
    //         *i = 0; // write something more funny here!
    //     }

    //     // We unwrap here as we want this code to exit if it fails. Real applications may want to handle this in a different way
    //     window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();

    //     sleep(Duration::from_millis(1000 / 60));
    // }
}
