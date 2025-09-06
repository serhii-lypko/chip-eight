use std::time::Duration;

use crate::instr::{Instr, InstrError};

pub const SCREEN_SIZE: (usize, usize) = (64, 32);
const PROGRAM_START: usize = 0x200;

pub struct C8 {
    pc: u16,

    /*
     * Index register called “I” which is used to point at locations in memory.
     *
     * In order to specify the memory addresses containing the data for a given sprite,
     * there must be some way to store an address for later use. The sixteen data registers
     * (V0 - VF) provided by CHIP-8 are only eight bits in length, and therefore could only
     * store addresses 00 to FF. The I register solves the fundamental addressing limitation.
     * CHIP-8 provides a special register that is used only to store memory addresses.
     * This register, called the I register, proves useful when performing operations involving
     * reading and writing to and from memory, most importantly, drawing graphics.
     */
    i: u16,

    /*
     * The CHIP-8 interpreter defines sixteen general purpose data registers, one for each hexadecimal digit:
     * V0 to VF. Each data register is eight bits in length, capable of storing unsigned integer
     * values between 0x00 and 0xFF inclusive.
     */
    registers: [u8; 16],

    memory: [u8; 4096],

    stack: [u16; 16],

    /*
     * There are two separate timer registers: The delay timer and the sound timer.
     * They both work the same way; they’re one byte in size, and as long as their value is above 0,
     * they should be decremented by one 60 times per second (ie. at 60 Hz).
     * This is independent of the speed of the fetch/decode/execute loop below.
     *
     * Delay timer doesn't automatically pause emulator - it's just a countdown value
     * that games can read and use for their own timing logic.
     * Timer counts down in background (60 Hz)
     */
    delay: u8,

    /*
     * The 1D array which rows are cotained sequentially.
     * Formula: index = y * width + x
     */
    screen: [bool; SCREEN_SIZE.0 * SCREEN_SIZE.1],
}

impl C8 {
    pub fn new() -> Self {
        let memory = [0u8; 4096];

        // TODO -> load font to memory (starting from 0)

        Self {
            pc: PROGRAM_START as u16,
            i: 0,
            registers: [0u8; 16],
            memory,
            stack: [0; 16],

            delay: 0,

            screen: [false; SCREEN_SIZE.0 * SCREEN_SIZE.1],
        }
    }

    pub fn load(&mut self, rom: &[u8]) {
        println!("The ROM length is: {:?}", rom.len());

        for (i, b) in rom.iter().enumerate() {
            self.memory[PROGRAM_START + i] = *b;
        }

        // self.print_instructions(rom.len());
    }

    pub fn tick(&mut self) {
        let opcode = self.fetch();

        if let Ok(instr) = self.decode(opcode) {
            self.pc += 2;

            let exec_res = self.execute(instr);
        };
    }

    fn fetch(&self) -> [u8; 4] {
        // Getting 2-byte slice
        let op = self
            .memory
            .get(self.pc as usize..(self.pc as usize + 2))
            .unwrap();

        let first_byte = op[0];
        let second_byte = op[1];

        // println!("Raw instr: {:x} {:x}", first_byte, second_byte);

        let nibble_1 = first_byte >> 4; // 1010_0000 >> 4 -> 0000_1010
        let nibble_2 = first_byte & 0x0F; // 0x0F = 0000_1111; 0110_1100 & 0x0F -> 0000_1100 (taking last 4 bits)

        let nibble_3 = second_byte >> 4;
        let nibble_4 = second_byte & 0x0F;

        // println!(
        //     "Nibbles: {:x} {:x} {:x} {:x}",
        //     nibble_1, nibble_2, nibble_3, nibble_4
        // );

        [nibble_1, nibble_2, nibble_3, nibble_4]
    }

    fn decode(&self, op: [u8; 4]) -> Result<Instr, InstrError> {
        /* Note: X and Y are always used to look up the values in registers */
        let decoded_instr = match op {
            // 00E0 (clear screen)
            [0x0, 0x0, 0xE, 0x0] => Instr::Clear,

            // 1NNN -> jump to location of NNN; NNN - is a 12-bit immediate memory address
            [0x1, a, b, c] => {
                let loc = nibbles_to_address(a, b, c);
                Instr::Jump(loc)
            }

            // 6XNN -> set register VX of NN
            [0x6, x, b, c] => {
                let val = nibbles_to_u8(b, c);
                Instr::StoreInReg(x, val)
            }

            // 7XNN -> add the value NN to register VX
            [0x7, x, b, c] => {
                let val = nibbles_to_u8(b, c);
                Instr::AddToReg(x, val)
            }

            // ANNN -> store memory address NNN in register I
            [0xA, a, b, c] => {
                let loc = nibbles_to_address(a, b, c);
                Instr::SetIndexReg(loc)
            }

            // DXYN -> draw a sprite at position VX, VY with N bytes of sprite
            // data starting at the address stored in I.
            // Set VF to 01 if any set pixels are changed to unset, and 00 otherwise.
            [0xD, x, y, c] => Instr::Draw(x, y, c),

            // NOTE -> just skip for now
            opcode => {
                Instr::Unknown(opcode[0], opcode[1], opcode[2], opcode[3])

                // TODO -> throw error?
            }
        };

        Ok(decoded_instr)
    }

    fn execute(&mut self, instr: Instr) {
        match instr {
            Instr::Clear => self.screen = [false; SCREEN_SIZE.0 * SCREEN_SIZE.1],
            Instr::Jump(loc) => self.pc = loc,
            Instr::StoreInReg(reg_index, val) => self.registers[reg_index as usize] = val,
            Instr::AddToReg(reg_index, val) => {
                self.registers[reg_index as usize] = self.registers[reg_index as usize] + val;
            }
            Instr::SetIndexReg(address) => self.i = address,
            Instr::Draw(x, y, n) => {
                let intersection = self.draw(x, y, n);
                self.set_flag(intersection);
            }
            Instr::Unknown(_, _, _, _) => {
                //
            }
        }
    }

    fn set_flag(&mut self, set: bool) {
        self.registers[0xF] = if set { 1 } else { 0 }
    }

    /*
        CHIP-8 sprites are always exactly 8 pixels wide. Height: from 1 to 15 pixels.
        Each consecutive byte in [memory] represents the next horizontal row of the sprite.
        Sprites are stored consecutively in memory with no headers, gaps or separators between them.

        sprites:
        --------
        11010011
        11000000
        10011110
        11110011
        11011000
        --------
        11011111
        11000111
        00000000
        --------
    */
    fn draw(&mut self, x: u8, y: u8, height: u8) -> bool {
        // This detects when the sprite collides with existing graphics on screen
        let mut intersection = false;

        let x = self.registers[x as usize];
        let y = self.registers[y as usize];

        for row in 0..height {
            for col in 0..8 {
                // Making modulo from the number of rows on the screen.
                // Each coordinate gets wrapped by its respective screen dimension to ensure
                // it stays within valid bounds. Y gets constrained to 0-31 range, X gets constrained to 0-63 range.

                // index = y * width + x
                // The index is the position in the 1D screen array that corresponds to a specific pixel coordinate.
                let idx = (y.wrapping_add(row) as usize % SCREEN_SIZE.1) * SCREEN_SIZE.0
                    + (x.wrapping_add(col) as usize % SCREEN_SIZE.0);

                /*
                    The & 1 operation isolates just the rightmost bit.
                    So we actually picking bit by bit from left to right byt shifting and masking it.

                    0010_1011 -> 0x2B
                    0010_1011 >> 7 -> 0000_0000
                    0010_1011 >> 6 -> 0000_0000
                    0010_1011 >> 5 -> 0000_0001
                    0010_1011 >> 4 -> 0000_0010
                    ...
                */
                let spr_px = (self.memory[self.i as usize + row as usize] >> (7 - col)) & 1 != 0;

                self.screen[idx] ^= spr_px;

                if spr_px && !self.screen[idx] {
                    intersection = true;
                }
            }
        }

        return intersection;
    }

    /* -- -- -- -- -- -- Playground -- -- -- -- -- -- */

    fn print_instructions(&self, limit: usize) {
        for i in (PROGRAM_START..PROGRAM_START + limit).step_by(2) {
            let first = self.memory[i];
            let second = self.memory[i + 1];

            println!("{:x} {:x}", first, second);
            println!("--------------------");

            /*
              How to join two bytes?


              let combined = (byte1 as u16) << 8 | (byte2 as u16);


              Or using u16::from_be_bytes() (big-endian):
              let combined = u16::from_be_bytes([byte1, byte2]);

              Little-endian version:
              let combined = u16::from_le_bytes([byte1, byte2]);


              The bit shift approach manually places byte1 in the high 8 bits and byte2 in the low 8 bits.
              The from_be_bytes/from_le_bytes methods are more explicit about byte ordering and often clearer in intent.

            */
        }
    }
}

// Always used for addresses in CHIP-8. Each nibble is 4 bits long.
fn nibbles_to_address(a: u8, b: u8, c: u8) -> u16 {
    let a = (a as u16) << 8; // 0000_XXXX_0000_0000
    let b = (b as u16) << 4; // 0000_0000_XXXX_0000
    let c = c as u16; // 0000_0000_0000_XXXX

    // Combining non-overlapping bit ranges
    a | b | c
}

fn nibbles_to_u8(b: u8, c: u8) -> u8 {
    let b = b << 4;
    let c = c;

    b | c
}
