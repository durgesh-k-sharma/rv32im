//! Safe Memory Model for the RV32IM Simulator.

use crate::error::SimError;
use std::collections::HashMap;

const PAGE_SHIFT: u32 = 12; // 4 KiB pages
const PAGE_SIZE: usize = 1 << PAGE_SHIFT; // 4096 bytes
const PAGE_MASK: u32 = (PAGE_SIZE as u32) - 1;

/// Safe paged memory model with bounds checking and lazy page allocation.
#[derive(Clone, Debug)]
pub struct Memory {
    pages: HashMap<u32, Box<[u8; PAGE_SIZE]>>,
    max_bytes: usize,
    allocated_bytes: usize,
}

impl Memory {
    /// Creates a new memory instance with a maximum allowed allocation limit.
    pub fn new(max_bytes: usize) -> Self {
        Self {
            pages: HashMap::new(),
            max_bytes,
            allocated_bytes: 0,
        }
    }

    /// Default 16 MiB memory instance.
    pub fn default_16mb() -> Self {
        Self::new(16 * 1024 * 1024)
    }

    fn get_or_allocate_page(&mut self, page_num: u32) -> Result<&mut [u8; PAGE_SIZE], SimError> {
        if self.pages.contains_key(&page_num) {
            return Ok(self.pages.get_mut(&page_num).unwrap());
        }

        if self.allocated_bytes + PAGE_SIZE > self.max_bytes {
            return Err(SimError::MemoryOutOfBounds {
                addr: page_num << PAGE_SHIFT,
                size: PAGE_SIZE,
            });
        }

        let page = Box::new([0u8; PAGE_SIZE]);
        self.pages.insert(page_num, page);
        self.allocated_bytes += PAGE_SIZE;
        Ok(self.pages.get_mut(&page_num).unwrap())
    }

    fn get_page(&self, page_num: u32) -> Option<&[u8; PAGE_SIZE]> {
        self.pages.get(&page_num).map(|p| p.as_ref())
    }

    pub fn read_u8(&self, addr: u32) -> Result<u8, SimError> {
        let page_num = addr >> PAGE_SHIFT;
        let offset = (addr & PAGE_MASK) as usize;
        match self.get_page(page_num) {
            Some(page) => Ok(page[offset]),
            None => Ok(0), // Unallocated pages read as zero
        }
    }

    pub fn write_u8(&mut self, addr: u32, val: u8) -> Result<(), SimError> {
        let page_num = addr >> PAGE_SHIFT;
        let offset = (addr & PAGE_MASK) as usize;
        let page = self.get_or_allocate_page(page_num)?;
        page[offset] = val;
        Ok(())
    }

    pub fn read_u16(&self, addr: u32) -> Result<u16, SimError> {
        let b0 = self.read_u8(addr)?;
        let b1 = self.read_u8(addr.wrapping_add(1))?;
        Ok(u16::from_le_bytes([b0, b1]))
    }

    pub fn write_u16(&mut self, addr: u32, val: u16) -> Result<(), SimError> {
        let bytes = val.to_le_bytes();
        self.write_u8(addr, bytes[0])?;
        self.write_u8(addr.wrapping_add(1), bytes[1])?;
        Ok(())
    }

    pub fn read_u32(&self, addr: u32) -> Result<u32, SimError> {
        let b0 = self.read_u8(addr)?;
        let b1 = self.read_u8(addr.wrapping_add(1))?;
        let b2 = self.read_u8(addr.wrapping_add(2))?;
        let b3 = self.read_u8(addr.wrapping_add(3))?;
        Ok(u32::from_le_bytes([b0, b1, b2, b3]))
    }

    pub fn write_u32(&mut self, addr: u32, val: u32) -> Result<(), SimError> {
        let bytes = val.to_le_bytes();
        self.write_u8(addr, bytes[0])?;
        self.write_u8(addr.wrapping_add(1), bytes[1])?;
        self.write_u8(addr.wrapping_add(2), bytes[2])?;
        self.write_u8(addr.wrapping_add(3), bytes[3])?;
        Ok(())
    }

    pub fn read_i8(&self, addr: u32) -> Result<i8, SimError> {
        self.read_u8(addr).map(|b| b as i8)
    }

    pub fn read_i16(&self, addr: u32) -> Result<i16, SimError> {
        self.read_u16(addr).map(|h| h as i16)
    }

    pub fn load_bytes(&mut self, addr: u32, data: &[u8]) -> Result<(), SimError> {
        for (i, &byte) in data.iter().enumerate() {
            self.write_u8(addr.wrapping_add(i as u32), byte)?;
        }
        Ok(())
    }

    pub fn read_bytes(&self, addr: u32, len: usize) -> Result<Vec<u8>, SimError> {
        let mut buf = Vec::with_capacity(len);
        for i in 0..len {
            buf.push(self.read_u8(addr.wrapping_add(i as u32))?);
        }
        Ok(buf)
    }

    pub fn read_null_terminated_string(
        &self,
        addr: u32,
        max_len: usize,
    ) -> Result<String, SimError> {
        let mut bytes = Vec::new();
        let mut curr = addr;
        while bytes.len() < max_len {
            let b = self.read_u8(curr)?;
            if b == 0 {
                break;
            }
            bytes.push(b);
            curr = curr.wrapping_add(1);
        }
        Ok(String::from_utf8_lossy(&bytes).to_string())
    }
}
