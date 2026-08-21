// CPU
pub struct Registers {
    pub af: u16, // Accumulator & Flags
    pub bc: u16, // BC
    pub de: u16, // DE
    pub hl: u16, // HL
    pub sp: u16, // Stack Pointer
    pub pc: u16, // Program Counter / Pointer
}

/*
The Flag Register (lower 8bit of AF register)

  Bit  Name  Set Clr  Expl.
  7    zf    Z   NZ   Zero Flag
  6    n     -   -    Add/Sub-Flag (BCD)
  5    h     -   -    Half Carry Flag (BCD)
  4    cy    C   NC   Carry Flag
  3-0  -     -   -    Not used (always zero)
*/

fn next_byte(&mut self, memory: &Interconnect) -> u8 {
    let byte = memory.read(self.regs.pc);
    self.regs.pc = self.regs.pc.wrapping_add(1);
    byte
}
pub fn step(&mut self, memory: &mut Interconnect) -> usize {
    self.handle_interrupts(memory);
    let opcode = self.next_byte(memory);
    // Execute opcode, return cycles taken
    match opcode {
        _=>panic!("Unknown Opcode: ${:02X} @ ${04X}", opcode, self.regs.pc)
    }
}

// Opcodes

fn op_00() {}