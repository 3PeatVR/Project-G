const PRG_ROM_PAGE_SIZE: usize = 16384;
const CHR_ROM_PAGE_SIZE: usize = 8192;

#[derive(Copy, Clone)]
pub enum Mirroring {
    Vertical,
    Horizontal,
    FourScreen,
    OneScreenUpper,
    OneScreenLower,
}

pub trait Mapper {
    fn get_prg_rom(&self, addr: u16) -> u8;
    fn get_chr_rom(&self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, value: u8);
    fn ppu_write(&mut self, addr: u16, value: u8);
    fn get_mirroring(&self) -> Mirroring;
    fn get_prg_ram(&self, addr: u16) -> Option<u8>;
    fn prg_ram_write(&mut self, addr: u16, value: u8);
}

pub struct Mapper0 {
    raw: Vec<u8>,
}

impl Mapper0 {
    pub fn new(raw: &Vec<u8>) -> Self {
        Mapper0 { raw: raw.to_vec() }
    }
}

struct Regs1 {
    control: u8,
    chr_bank_0: u8,
    chr_bank_1: u8,
    prg_bank: u8,
}

impl Regs1 {
    fn new() -> Self {
        Regs1 { control: 0xC, chr_bank_0: 0, chr_bank_1: 0, prg_bank: 0 }
    }
}

pub struct Mapper1 {
    registers: Regs1,

    shift_register: u8,
    write_count: u8,
    raw: Vec<u8>,
    chr_ram: Vec<u8>,
    prg_ram: Vec<u8>,
}

impl Mapper1 {
    fn new(raw: &Vec<u8>) -> Self {
        Mapper1 {
            registers: Regs1::new(),
            shift_register: 0,
            write_count: 0,
            raw: raw.to_vec(),
            chr_ram: vec![0; 8192],
            prg_ram: vec![0; 8192 * 32]
        }
    }
}
pub struct Mapper2 {
    bank_select: u8,

    chr_ram: Vec<u8>,
    raw: Vec<u8>,
}

impl Mapper2 {
    fn new(raw: &Vec<u8>) -> Self {
        Mapper2 {
            bank_select: 0,
            chr_ram: vec![0; 8192],
            raw: raw.to_vec(),
        }
    }
}

struct Regs4 {
    bank_select: u8,
    nametable_arrangement: u8,
    nametable_arrangement_is_set: bool,
    prg_ram_protect: u8,
    irq_latch: u8,
    irq_reload: u8,
    irq_disable: u8,
    irq_enable: u8,

    chr_bank_2k_1: u8,
    chr_bank_2k_2: u8,
    chr_bank_1k_1: u8,
    chr_bank_1k_2: u8,
    chr_bank_1k_3: u8,
    chr_bank_1k_4: u8,

    prg_rom_bank_1: u8,
    prg_rom_bank_2: u8,
}

impl Regs4 {
    fn new() -> Self {
        Regs4 {
            bank_select: 0,
            nametable_arrangement: 0,
            nametable_arrangement_is_set: false,
            prg_ram_protect: 0,
            irq_latch: 0,
            irq_reload: 0,
            irq_disable: 0,
            irq_enable: 0,
            
            chr_bank_2k_1: 0,
            chr_bank_2k_2: 0,
            chr_bank_1k_1: 0,
            chr_bank_1k_2: 0,
            chr_bank_1k_3: 0,
            chr_bank_1k_4: 0,
            
            prg_rom_bank_1: 0,
            prg_rom_bank_2: 0,
        }
    }
}

pub struct Mapper4 {
    registers: Regs4,

    raw: Vec<u8>,
    chr_ram: Vec<u8>,
    prg_ram: Vec<u8>,
}

impl Mapper4 {
    fn new(raw: &Vec<u8>) -> Self {
        Mapper4 {
            registers: Regs4::new(),
            raw: raw.to_vec(),
            chr_ram: vec![0; 8192 * 32],
            prg_ram: vec![0; 8192],
        }
    }

    fn get_chr_bank(&self, addr: u16) -> usize {
        let inversion = self.registers.bank_select & 0x80 != 0;
        let bank: usize = match addr {
            0x0000..=0x03FF => {
                if inversion {
                    self.registers.chr_bank_1k_1 as usize
                } else {
                    (self.registers.chr_bank_2k_1 & 0xFE) as usize
                }
            },
            0x0400..=0x07FF => {
                if inversion {
                    self.registers.chr_bank_1k_2 as usize
                } else {
                    (self.registers.chr_bank_2k_1 | 0x01) as usize
                }
            },
            0x0800..=0x0BFF => {
                if inversion {
                    self.registers.chr_bank_1k_3 as usize
                } else {
                    (self.registers.chr_bank_2k_2 & 0xFE) as usize
                }
            },
            0x0C00..=0x0FFF => {
                if inversion {
                    self.registers.chr_bank_1k_4 as usize
                } else {
                    (self.registers.chr_bank_2k_2 | 0x01) as usize
                }
            },
            0x1000..= 0x13FF => {
                if inversion {
                    (self.registers.chr_bank_2k_1 & 0xFE) as usize
                } else {
                    self.registers.chr_bank_1k_1 as usize
                }
            },
            0x1400..=0x17FF => {
                if inversion {
                    (self.registers.chr_bank_2k_1 | 0x01) as usize
                } else {
                    self.registers.chr_bank_1k_2 as usize
                }
            },
            0x1800..=0x1BFF => {
                if inversion {
                    (self.registers.chr_bank_2k_2 & 0xFE) as usize
                } else {
                    self.registers.chr_bank_1k_3 as usize
                }
            },
            0x1C00..=0x1FFF => {
                if inversion {
                    (self.registers.chr_bank_2k_2 | 0x01) as usize
                } else {
                    self.registers.chr_bank_1k_4 as usize
                }
            }
            _ => { 0 }
        };
        return bank;
    }
}

pub struct Rom {
    pub mapper: Box<dyn Mapper>
}

impl Mapper for Mapper0 {
    fn get_prg_rom(&self, addr: u16) -> u8 {
        let prg_rom_size = self.raw[4] as usize * PRG_ROM_PAGE_SIZE;
        let skip_trainer = self.raw[6] & 0b100 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };
        let offset = (addr as usize - 0x8000) % prg_rom_size;
        return self.raw[prg_rom_start + offset];
    }

    fn get_chr_rom(&self, addr: u16) -> u8 {
        let prg_rom_size = self.raw[4] as usize * PRG_ROM_PAGE_SIZE;
        let skip_trainer = self.raw[6] & 0b100 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };

        let chr_rom_start = prg_rom_start + prg_rom_size;
        self.raw[chr_rom_start + addr as usize]
    }

    fn get_mirroring(&self) -> Mirroring {
        let four_screen = self.raw[6] & 0b1000 != 0;
        let vertical_mirroring = self.raw[6] & 0b1 != 0;

        match (four_screen, vertical_mirroring) {
            (true,_) => Mirroring::FourScreen,
            (false, true) => Mirroring::Vertical,
            (false, false) => Mirroring::Horizontal,
        }
    }

    fn cpu_write(&mut self, _addr: u16, _value: u8) { }

    fn ppu_write(&mut self, addr: u16, value: u8) {
        let prg_rom_size = self.raw[4] as usize * PRG_ROM_PAGE_SIZE;
        let skip_trainer = self.raw[6] & 0b100 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };

        let chr_rom_start = prg_rom_start + prg_rom_size;
        self.raw[chr_rom_start + addr as usize] = value;
    }

    fn get_prg_ram(&self, _addr: u16) -> Option<u8> {
        return None;
    }

    fn prg_ram_write(&mut self, _addr: u16, _value: u8) { }
    
}

impl Mapper for Mapper1 {
    fn get_prg_rom(&self, addr: u16) -> u8 {
        let mode = (self.registers.control >> 2) & 0b11;
        let prg_bank = (self.registers.prg_bank & 0x0F) as usize;
        let prg_rom_banks = self.raw[4] as usize;

        let prg_rom_size = prg_rom_banks * PRG_ROM_PAGE_SIZE;
        let skip_trainer = self.raw[6] & 0b100 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };
        let bank_offset = (addr as usize) & 0x3FFF;

        let bank = match mode {
            0 | 1 => (prg_bank & 0x0E) | if addr >= 0xC000 { 1 } else { 0 },
            2 => {
                if addr < 0xC000 { 0 } else { prg_bank }
            }
            3 => {
                if addr < 0xC000 { prg_bank } else { prg_rom_banks - 1 }
            }
            _ => unreachable!(),
        };

        let offset = (bank % prg_rom_banks) * PRG_ROM_PAGE_SIZE + bank_offset;
        self.raw[prg_rom_start + (offset % prg_rom_size)]
    }

    
    fn get_chr_rom(&self, addr: u16) -> u8 {
        let mode = self.registers.control & 0x10 != 0;
        let bank_offset = addr as usize & 0x0FFF;

        let bank = if mode {
            if addr < 0x1000 {
                (self.registers.chr_bank_0 & 0x1F) as usize
            } else {
                (self.registers.chr_bank_1 & 0x1F) as usize
            }
        } else {
            ((self.registers.chr_bank_0 & 0x1E) as usize) * 2
                + ((addr as usize >> 12) & 1)
        };

        let offset = bank * 0x1000 + bank_offset;

        let chr_rom_size = self.raw[5] as usize * CHR_ROM_PAGE_SIZE;

        if chr_rom_size == 0 {
            return self.chr_ram[offset % self.chr_ram.len()];
        }

        let skip_trainer = self.raw[6] & 0x04 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };
        let chr_rom_start = prg_rom_start + self.raw[4] as usize * PRG_ROM_PAGE_SIZE;

        self.raw[chr_rom_start + (offset % chr_rom_size)]
    }


    fn get_mirroring(&self) -> Mirroring {
        let nt_arrangement = self.registers.control & 0b11;
        match nt_arrangement {
            0 => Mirroring::OneScreenLower,
            1 => Mirroring::OneScreenUpper,
            2 => Mirroring::Vertical,
            3 => Mirroring::Horizontal,
            _ => unreachable!(),
        }
    }

    fn cpu_write(&mut self, addr: u16, value: u8) {
        if value & 0x80 != 0 {
            self.write_count = 0;
            self.shift_register = 0;
            self.registers.control = self.registers.control | 12;
            return;
        }
        
        self.shift_register |= (value & 1) << self.write_count;
        self.write_count += 1;
        if self.write_count == 5 {
            match addr {
                0x8000..=0x9FFF => {
                    self.registers.control = self.shift_register
                },
                0xA000..=0xBFFF => {
                    self.registers.chr_bank_0 = self.shift_register
                },
                0xC000..=0xDFFF => {
                    self.registers.chr_bank_1 = self.shift_register
                },
                0xE000..=0xFFFF => {
                    self.registers.prg_bank = self.shift_register
                }
                _=> return,
            }
            self.shift_register = 0;
            self.write_count = 0;
        }
    }

    fn ppu_write(&mut self, addr: u16, value: u8) {
        let mode = self.registers.control & 0x10 != 0;
        let bank_offset = addr as usize & 0x0FFF;

        let bank = if mode {
            if addr < 0x1000 {
                (self.registers.chr_bank_0 & 0x1F) as usize
            } else {
                (self.registers.chr_bank_1 & 0x1F) as usize
            }
        } else {
            ((self.registers.chr_bank_0 & 0x1E) as usize) * 2
                + ((addr as usize >> 12) & 1)
        };

        let offset = bank * 0x1000 + bank_offset;

        let chr_rom_size = self.raw[5] as usize * CHR_ROM_PAGE_SIZE;

        if chr_rom_size == 0 {
            let ram_offset = offset % self.chr_ram.len();
            self.chr_ram[ram_offset] = value;
        }
    }

    fn get_prg_ram(&self, addr: u16) -> Option<u8> {
        let prg_ram_enabled: bool = self.registers.prg_bank & 0x10 == 0
            || self.registers.chr_bank_0 & 0x10 == 0
            || self.registers.chr_bank_1 & 0x10 == 0;
        
        if prg_ram_enabled {
            return Some(self.prg_ram[(addr - 0x6000) as usize]);
        } else {
            return None;
        }
    }

    fn prg_ram_write(&mut self, addr: u16, value: u8) {
        let prg_ram_enabled: bool = self.registers.prg_bank & 0x10 == 0
            || self.registers.chr_bank_0 & 0x10 == 0
            || self.registers.chr_bank_1 & 0x10 == 0;
        
        if prg_ram_enabled {
            self.prg_ram[(addr - 0x6000) as usize] = value;
        }
    }

}

impl Mapper for Mapper2 {
    fn get_mirroring(&self) -> Mirroring {
        let is_vertical: bool = self.raw[6] & 0x01 != 0;
        if is_vertical { Mirroring::Vertical } else { Mirroring::Horizontal }
    }
    
    fn get_prg_ram(&self, _addr: u16) -> Option<u8> {
        return Some(0x0);
    }

    fn prg_ram_write(&mut self, _addr: u16, _value: u8) {}

    fn get_prg_rom(&self, addr: u16) -> u8 {
        let prg_rom_banks = self.raw[4] as usize;

        let prg_rom_size = prg_rom_banks * PRG_ROM_PAGE_SIZE;
        let skip_trainer = self.raw[6] & 0b100 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };
        let bank_offset = (addr as usize) & 0x3FFF;
        let bank = if addr < 0xC000 {
            self.bank_select as usize
        } else {
            prg_rom_banks - 1
        };

        let offset = (bank % prg_rom_banks) * PRG_ROM_PAGE_SIZE + bank_offset;
        self.raw[prg_rom_start + (offset % prg_rom_size)]
    }

    fn get_chr_rom(&self, addr: u16) -> u8 {
        let offset = addr as usize;
        let ram_offset = offset % self.chr_ram.len();
        return self.chr_ram[ram_offset];
    }

    fn cpu_write(&mut self, _addr: u16, value: u8) {
        self.bank_select = value & 0x0F;
    }

    fn ppu_write(&mut self, addr: u16, value: u8) {
        let offset = addr as usize;
        let ram_offset = offset % self.chr_ram.len();
        self.chr_ram[ram_offset] = value;
    }

}

impl Mapper for Mapper4 {
    fn get_mirroring(&self) -> Mirroring {
        if self.registers.nametable_arrangement_is_set {
            if self.registers.nametable_arrangement & 0x1 == 0 {
                return Mirroring::Vertical;
            } else {
                return Mirroring::Horizontal;
            }
        } else {
            let is_vertical: bool = self.raw[6] & 0x01 != 0;
            if is_vertical { Mirroring::Vertical } else { Mirroring::Horizontal }
        }
    }

    fn cpu_write(&mut self, addr: u16, value: u8) {
        match addr {
            0x8000..=0x9FFF => {
                if addr % 2 == 0 {
                    self.registers.bank_select = value;
                } else {
                    let bank = self.registers.bank_select & 0x07;
                    match bank {
                        0 => self.registers.chr_bank_2k_1 = value,
                        1 => self.registers.chr_bank_2k_2 = value,
                        2 => self.registers.chr_bank_1k_1 = value,
                        3 => self.registers.chr_bank_1k_2 = value,
                        4 => self.registers.chr_bank_1k_3 = value,
                        5 => self.registers.chr_bank_1k_4 = value,
                        6 => self.registers.prg_rom_bank_1 = value,
                        7 => self.registers.prg_rom_bank_2 = value,
                        _ => { },
                    }
                }
            },
            0xA000..=0xBFFF => {
                if addr % 2 == 0 {
                    self.registers.nametable_arrangement_is_set = true;
                    self.registers.nametable_arrangement = value;
                } else {
                    self.registers.prg_ram_protect = value;
                }
            },
            0xC000..=0xDFFF => {
                if addr % 2 == 0 {
                    self.registers.irq_latch = value;
                } else {
                    self.registers.irq_reload = value;
                }
            },
            0xE000..=0xFFFF => {
                if addr % 2 == 0 {
                    self.registers.irq_disable = value;
                } else {
                    self.registers.irq_enable = value;
                }
            },
            _ => { }
        }
    }

    fn ppu_write(&mut self, addr: u16, value: u8) {
        let bank: usize = self.get_chr_bank(addr);

        let offset: usize = (addr as usize & 0x03FF) + 0x0400 * bank;

        let chr_rom_size = self.raw[5] as usize * CHR_ROM_PAGE_SIZE;

        if chr_rom_size == 0 {
            let ram_offset = offset % self.chr_ram.len();
            self.chr_ram[ram_offset] = value;
        }
    }
    
    fn get_chr_rom(&self, addr: u16) -> u8 {
        let bank: usize = self.get_chr_bank(addr);

        let offset: usize = (addr as usize & 0x03FF) + 0x0400 * bank;

        let chr_rom_size = self.raw[5] as usize * CHR_ROM_PAGE_SIZE;

        if chr_rom_size == 0 {
            return self.chr_ram[offset % self.chr_ram.len()];
        }

        let skip_trainer = self.raw[6] & 0x04 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };
        let chr_rom_start = prg_rom_start + self.raw[4] as usize * PRG_ROM_PAGE_SIZE;

        self.raw[chr_rom_start + (offset % chr_rom_size)]

    }

    fn get_prg_rom(&self, addr: u16) -> u8 {
        let prg_banks = self.raw[4] as usize * 2;
        let last = prg_banks - 1;
        let mode = self.registers.bank_select & 0x40 != 0;
        let bank = match addr {
            0x8000..=0x9FFF => {
                if mode {
                   last - 1 as usize
                } else {
                    self.registers.prg_rom_bank_1 as usize
                }
            },
            0xA000..=0xBFFF => {
                self.registers.prg_rom_bank_2 as usize
            },
            0xC000..=0xDFFF => {
                if mode {
                    self.registers.prg_rom_bank_1 as usize
                } else {
                   last - 1 as usize
                }
            },
            0xE000..=0xFFFF => last as usize,
            _ => 0,
        };

        let skip_trainer = self.raw[6] & 0x04 != 0;
        let prg_rom_start = 16 + if skip_trainer { 512 } else { 0 };
       

        let offset = (bank % prg_banks) * 0x2000 + (addr as usize & 0x1FFF);

        self.raw[prg_rom_start + offset]

    }

    fn get_prg_ram(&self, addr: u16) -> Option<u8> {
        if self.registers.prg_ram_protect & 0x80 != 0 {
            return Some(self.prg_ram[(addr - 0x6000) as usize]);
        } else {
            return None;
        }
    }

    fn prg_ram_write(&mut self, addr: u16, value: u8) {
        if self.registers.prg_ram_protect & 0x40 == 0 {
            self.prg_ram[(addr - 0x6000) as usize] = value
        }
    }
}

impl Rom {
    pub fn new(raw: &Vec<u8>) -> Result<Self,()> {
        let number = raw[7] & 0b1111_0000 | raw[6] >> 4;
        match number {
            0 => Ok(Rom{ mapper: Box::new(Mapper0::new(raw)) }),
            1 => Ok(Rom{ mapper: Box::new(Mapper1::new(raw)) }),
            2 => Ok(Rom{ mapper: Box::new(Mapper2::new(raw)) }),
            4 => Ok(Rom{ mapper: Box::new(Mapper4::new(raw)) }),
            _ => Err(println!("Number not supported {}", number)),
        }
    }
}
