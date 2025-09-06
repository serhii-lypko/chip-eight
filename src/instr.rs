use std::fmt;

#[derive(Copy, Clone, Debug)]
pub struct V(pub u8);

// TODO -> use wrapped value for X?
pub enum Instr {
    Clear,
    Jump(u16),
    StoreInReg(u8, u8),
    AddToReg(u8, u8),
    SetIndexReg(u16),

    Draw(u8, u8, u8),

    Unknown(u8, u8, u8, u8),
}

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Instr::Clear => write!(f, "00E0: Clear Screen"),
            Instr::Jump(addr) => write!(f, "1{:03X}: Jump to {:03x}", addr, addr),
            Instr::StoreInReg(reg, val) => write!(
                f,
                "6{:X}{:02X}: Store ${:02x} in Register V{:x}",
                reg, val, val, reg
            ),
            Instr::AddToReg(reg, val) => write!(
                f,
                "7{:X}{:02X}: Add ${:02x} to Register V{:x}",
                reg, val, val, reg
            ),
            Instr::SetIndexReg(addr) => {
                write!(f, "A{:03X}: Set Index Register to {:03x}", addr, addr)
            }
            Instr::Draw(x, y, height) => write!(
                f,
                "D{:X}{:X}{:X}: Draw Sprite at (V{:x}, V{:x}) height {}",
                x, y, height, x, y, height
            ),

            Instr::Unknown(x, a, b, c) => write!(f, "--> Unknown: {:X}{:X}{:X}{:X}", x, a, b, c),
        }
    }
}

#[derive(Debug, Clone)]
pub struct InstrError;
