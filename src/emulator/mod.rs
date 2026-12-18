mod cpu;
mod memory;

use crate::Message;
use std::sync::mpsc::Receiver;

#[derive(Clone)]
pub struct Emulator {
    cpu: cpu::Cpu,
    memory: memory::Memory,
}

impl Emulator {
    pub fn new() -> Self {
        Self {
            cpu: cpu::Cpu::new(),
            memory: memory::Memory::new(),
        }
    }

    pub fn load_program(&mut self, program: Vec<u8>) {
        self.memory.load_program(program);
    }

    pub fn start(
        &mut self,
        display: &mut [[u8; 128]; 64],
        keyboard_receiver: Receiver<u16>,
        sender: &relm4::Sender<Message>,
    ) {
        self.cpu.run(
            &mut self.memory.memory,
            &mut self.memory.stack,
            display,
            &keyboard_receiver,
            sender,
        );
    }
}
