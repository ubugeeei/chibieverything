const MEMORY_SIZE: usize = 128 * 1024 * 1024; // 128MB
const UART_BASE: u32 = 0x10000000;

pub struct Memory {
    data: Vec<u8>,
    pub uart_output: Vec<u8>,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            data: vec![0; MEMORY_SIZE],
            uart_output: Vec::new(),
        }
    }

    pub fn load8(&self, addr: u32) -> u8 {
        self.data[addr as usize]
    }

    pub fn store8(&mut self, addr: u32, value: u8) {
        if addr == UART_BASE {
            self.uart_output.push(value);
            return;
        }
        self.data[addr as usize] = value;
    }

    pub fn load32(&self, addr: u32) -> u32 {
        let addr = addr as usize;
        u32::from_le_bytes([
            self.data[addr],
            self.data[addr + 1],
            self.data[addr + 2],
            self.data[addr + 3],
        ])
    }

    pub fn store32(&mut self, addr: u32, value: u32) {
        if addr == UART_BASE {
            self.uart_output.push(value as u8);
            return;
        }
        let addr = addr as usize;
        let bytes = value.to_le_bytes();
        self.data[addr] = bytes[0];
        self.data[addr + 1] = bytes[1];
        self.data[addr + 2] = bytes[2];
        self.data[addr + 3] = bytes[3];
    }

    pub fn load_program(&mut self, program: &[u8], offset: u32) {
        let offset = offset as usize;
        self.data[offset..offset + program.len()].copy_from_slice(program);
    }

    pub fn uart_output_str(&self) -> String {
        String::from_utf8_lossy(&self.uart_output).to_string()
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_store_roundtrip() {
        let mut mem = Memory::new();
        mem.store32(0x100, 0xDEADBEEF);
        assert_eq!(mem.load32(0x100), 0xDEADBEEF);
    }

    #[test]
    fn uart_output() {
        let mut mem = Memory::new();
        mem.store8(UART_BASE, b'H');
        mem.store8(UART_BASE, b'i');
        assert_eq!(mem.uart_output_str(), "Hi");
    }
}
