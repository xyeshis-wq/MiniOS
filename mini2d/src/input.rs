use glam::Vec2;
use winit::keyboard::KeyCode;

/// Состояние ввода на кадр (нажато в этом кадре / удерживается).
#[derive(Clone, Debug, Default)]
pub struct InputState {
    pub keys_held: Vec<KeyCode>,
    pub keys_pressed: Vec<KeyCode>,
    pub mouse_pos: Vec2,
    pub mouse_delta: Vec2,
    pub mouse_left_held: bool,
    pub mouse_left_pressed: bool,
}

impl InputState {
    pub(crate) fn clear_frame(&mut self) {
        self.keys_pressed.clear();
        self.mouse_delta = Vec2::ZERO;
        self.mouse_left_pressed = false;
    }

    pub fn key_held(&self, key: KeyCode) -> bool {
        self.keys_held.contains(&key)
    }

    pub fn key_pressed(&self, key: KeyCode) -> bool {
        self.keys_pressed.contains(&key)
    }
}

