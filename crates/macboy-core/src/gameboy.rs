use crate::{
    cartridge::MBC,
    cpu::{Interrupt, CPU},
    gpu::{GpuEvent, VRAM},
    utility::ui_state::UIState,
};

pub struct Gameboy<'a> {
    cpu: CPU<'a>,
    gpu: VRAM,
    ui_state: UIState,
    ui_changed: bool,
}

impl<'a> Gameboy<'a> {
    pub fn go(&mut self, ui_state: Option<UIState>) -> u64 {
        let ticks = self.cpu.exec_next_instruction();
        let gpu_event = self.gpu.go(ticks);

        match gpu_event {
            GpuEvent::LCD => {
                self.cpu.request_interrupt(Interrupt::LCD);
            }
            GpuEvent::VBlank => {
                self.cpu.request_interrupt(Interrupt::VBlank);
            }
            _ => {}
        }

        if let Some(new_ui_state) = ui_state {
            if UIState::has_negative_edge(&self.ui_state, &new_ui_state) {
                self.cpu.request_interrupt(Interrupt::Joypad);
            }
            self.ui_state = new_ui_state;
        }

        ticks
    }
}
