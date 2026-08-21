// RAM
pub fn new() -> Wram {
    Wram {
        bytes: vec![0; WRAM_SIZE],
    }
}

pub fn read(&self, address: u16) -> u8 {
    self.bytes[address as usize];
}

pub fn write(&mut self, address: u16, data: u8) {
    self.bytes[address as usize] = data;
}

// ROM
pub fn load(path: String) -> Rom {
    let mut buffer = Vec::new();
    let mut file = File::open(path).expect("Invalid ROM path");
    file.read_to_end(&mut buffer).expect("Failed to read ROM");

    Rom {
        bytes: buffer;
    }
}

// Memory Mapping
/*
  General Memory Map
  0000-3FFF   16KB ROM Bank 00     (in cartridge, fixed at bank 00)
  4000-7FFF   16KB ROM Bank 01..NN (in cartridge, switchable bank number)
  8000-9FFF   8KB Video RAM (VRAM) (switchable bank 0-1 in CGB Mode)
  A000-BFFF   8KB External RAM     (in cartridge, switchable bank, if any)
  C000-CFFF   4KB Work RAM Bank 0 (WRAM)
  D000-DFFF   4KB Work RAM Bank 1 (WRAM)  (switchable bank 1-7 in CGB Mode)
  E000-FDFF   Same as C000-DDFF (ECHO)    (typically not used)
  FE00-FE9F   Sprite Attribute Table (OAM)
  FEA0-FEFF   Not Usable
  FF00-FF7F   I/O Ports
  FF80-FFFE   High RAM (HRAM)
  FFFF        Interrupt Enable Register

*/

pub fn new(_rom: Rom) -> Interconnect {
    Interconnect {
        rom: _rom,
        gpu: Gpu::new(),
        wram: Wram::new(),
        hram: Hram::new(),
    }
}

pub fn read(&self, address: u16) -> u8 {
    match address {
        ROM_START  ... ROM_BANK_END => self.rom.read(address),
        VRAM_START ... VRAM_END     => self.gpu.read(address),
        ERAM_START ... ERAM_END     => self.rom.read(address),
        WRAM_START ... WRAM_END     => self.wram.read(address),
        ECHO_START ... ECHO_END     => self.wram.read(address),
        OAM_START  ... OAM_END      => self.gpu.read(address),
        HRAM_START ... HRAM_END     => self.hram.read(address),
        _ => panic!("Invalid memory access")
    }
}