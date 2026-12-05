use crate::*;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::OnceCell;
use firefly_rust as ff;

static mut STATE: OnceCell<State> = OnceCell::new();

pub type Image = Vec<u8>;
pub type Images = Vec<Image>;

pub struct State {
    pub game: bitsy_file::Game,
    pub segments: bitsy_file::Segments,
    pub n_segments: usize,
    pub room: usize,
    pub update_frame: u16,
    pub render_frame: u16,
    pub dialog_frame: u16,
    pub room_dirty: bool,
    pub held_for: u32,
    /// Input on the previous frame.
    pub dpad: ff::DPad4,
    pub buttons: ff::Buttons,
    /// Currently active dialog.
    pub dialog: Dialog,
    pub script_state: bitsy_script::State,
    /// Tiles in the current room.
    pub tiles: Vec<(u8, Images)>,
    pub font: ff::FontBuf,
}

impl State {
    pub fn pos(&self) -> bitsy_file::Position {
        bitsy_file::Position {
            x: self.script_state.pos_x,
            y: self.script_state.pos_y,
        }
    }

    pub fn set_pos(&mut self, pos: bitsy_file::Position) {
        self.script_state.pos_x = pos.x;
        self.script_state.pos_y = pos.y;
    }

    pub fn set_room(&mut self, room_id: String) {
        let maybe_room = self.game.rooms.iter().position(|room| room.id == room_id);
        let Some(room_idx) = maybe_room else {
            return;
        };
        self.room = room_idx;
        self.script_state.room = room_id;

        let room = &self.game.rooms[room_idx];
        if let Some(pal) = &room.palette_id {
            self.script_state.palette = pal.clone();
        }
        self.reload_tiles();
        self.room_dirty = true;
    }

    fn reload_tiles(&mut self) {
        let room = &self.game.rooms[self.room];
        self.tiles.clear();
        for (tile_id, i) in room.tiles.iter().zip(0u8..) {
            if tile_id == "0" {
                continue;
            }
            let Some(tile) = &self.game.get_tile(tile_id) else {
                continue;
            };
            let tile = (*tile).clone();
            let primary = match tile.colour_id {
                Some(c) => c as u8,
                None => 1,
            };
            let mut images = Vec::new();
            for frame in tile.animation_frames {
                let image = parse_image(&frame, primary);
                images.push(image);
            }
            self.tiles.push((i, images));
        }
    }
}

fn set_state(state: State) {
    #[allow(static_mut_refs)]
    unsafe { STATE.set(state) }.ok().unwrap();
}

pub fn get_state() -> &'static mut State {
    #[allow(static_mut_refs)]
    unsafe { STATE.get_mut() }.unwrap()
}

pub fn load_state() {
    let raw = ff::load_file_buf("main").unwrap();
    let raw = raw.into_bytes();
    let raw = alloc::str::from_utf8(&raw).unwrap();
    let segments = bitsy_file::Segments::new(raw);
    let n_segments = segments.len();
    let Some(font) = ff::load_file_buf("font") else {
        panic!("font not found")
    };
    let state = State {
        game: bitsy_file::Game::default(),
        segments,
        n_segments,
        font: font.into_font(),
        room: 0,
        update_frame: 0,
        render_frame: 0,
        dialog_frame: 0,
        held_for: 0,
        room_dirty: true,
        dpad: ff::DPad4::default(),
        buttons: ff::Buttons::default(),
        dialog: Dialog::default(),
        tiles: Vec::new(),
        script_state: bitsy_script::State {
            seed: ff::get_random(),
            ..Default::default()
        },
    };
    set_state(state);
}
