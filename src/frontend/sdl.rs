use crate::framebuffer::{
    Framebuffer,
    SCREEN_HEIGHT,
    SCREEN_WIDTH,
};

use crate::controller::{
    NesButton,
    ControllerState,
};

pub const WINDOW_SCALE: u32 =
    2;

pub const WINDOW_WIDTH: u32 =
    SCREEN_WIDTH as u32
        * WINDOW_SCALE;

pub const WINDOW_HEIGHT: u32 =
    SCREEN_HEIGHT as u32
        * WINDOW_SCALE;

use sdl2::{
    event::Event,
    keyboard::Keycode,
    pixels::PixelFormatEnum,
    render::{
        Canvas,
        Texture,
        TextureCreator,
    },
    video::{
        Window,
        WindowContext,
    },
    EventPump,
    Sdl,
};

pub struct SdlFrontend {
    _sdl:
        Sdl,

    canvas:
        Canvas<Window>,

    event_pump:
        EventPump,

    rgba_buffer:
        Vec<u8>,

    controller_1_state:
        ControllerState,
}

pub fn create_frame_texture<'a>(
    creator:
        &'a TextureCreator<
            WindowContext,
        >,
) -> Result<Texture<'a>, String> {
    creator
        .create_texture_streaming(
            PixelFormatEnum::RGBA32,
            SCREEN_WIDTH as u32,
            SCREEN_HEIGHT as u32,
        )
        .map_err(
            |error|
                error.to_string(),
        )
}

fn debug_rgba(
    color_index: u8,
) -> [u8; 4] {
    let level =
        (color_index >> 4)
            & 0x03;

    let luminance =
        match level {
            0 => 48,
            1 => 112,
            2 => 176,
            _ => 240,
        };

    [
        luminance,
        luminance,
        luminance,
        0xFF,
    ]
}

    fn keycode_to_nes_button(
        keycode: Keycode,
    ) -> Option<NesButton> {
        match keycode {
            Keycode::X =>
                Some(
                    NesButton::A,
                ),

            Keycode::Z =>
                Some(
                    NesButton::B,
                ),

            Keycode::LShift
            | Keycode::RShift =>
                Some(
                    NesButton::Select,
                ),

            Keycode::Return =>
                Some(
                    NesButton::Start,
                ),

            Keycode::Up =>
                Some(
                    NesButton::Up,
                ),

            Keycode::Down =>
                Some(
                    NesButton::Down,
                ),

            Keycode::Left =>
                Some(
                    NesButton::Left,
                ),

            Keycode::Right =>
                Some(
                    NesButton::Right,
                ),

            _ =>
                None,
        }
    }

impl SdlFrontend {
    pub fn new()
        -> Result<Self, String>
    {
        let sdl =
            sdl2::init()
                .map_err(
                    |error|
                        error.to_string(),
                )?;

        let video =
            sdl.video()
                .map_err(
                    |error|
                        error.to_string(),
                )?;

        let window =
            video
                .window(
                    "rust_nes",
                    WINDOW_WIDTH,
                    WINDOW_HEIGHT,
                )
                .position_centered()
                .resizable()
                .build()
                .map_err(
                    |error|
                        error.to_string(),
                )?;

        let mut canvas =
            window
                .into_canvas()
                .accelerated()
                .build()
                .map_err(
                    |error|
                        error.to_string(),
                )?;

        canvas
            .set_logical_size(
                SCREEN_WIDTH as u32,
                SCREEN_HEIGHT as u32,
            )
            .map_err(
                |error|
                    error.to_string(),
            )?;

        canvas
            .set_integer_scale(
                true,
            )?;

        let event_pump =
            sdl
                .event_pump()
                .map_err(
                    |error|
                        error.to_string(),
                )?;

        let rgba_buffer =
            vec![
                0;
                SCREEN_WIDTH
                    * SCREEN_HEIGHT
                    * 4
            ];

        let controller_1_state =
            ControllerState::default();

        Ok(
            Self {
                _sdl:
                    sdl,

                canvas,

                event_pump,

                rgba_buffer,
                controller_1_state,
            },
        )
    }


    pub fn texture_creator(
        &self,
    ) -> TextureCreator<WindowContext> {
        self.canvas
            .texture_creator()
    }

    // Convert each logical NES framebuffer pixel into four consecutive
    // RGBA bytes for the SDL texture. `frame_pixel` is a borrowed
    // `FramePixel`, while `rgba` is the matching mutable four-byte chunk:
    //
    // framebuffer pixel 0 -> rgba_buffer[0..4]
    // framebuffer pixel 1 -> rgba_buffer[4..8]
    // framebuffer pixel 2 -> rgba_buffer[8..12]
    //
    // `debug_rgba` returns [R, G, B, A]. Destructuring that array gives
    // the four channel values, which are then written into the chunk.
    fn convert_framebuffer(
        &mut self,
        framebuffer:
            &Framebuffer,
    ) {
        for (
            frame_pixel,
            rgba,
        ) in framebuffer
            .pixels()
            .iter()
            .zip(
                self.rgba_buffer
                    .chunks_exact_mut(4),
            )
        {
            let [
                r,
                g,
                b,
                a,
            ] =
                debug_rgba(
                    frame_pixel
                        .color_index(),
                );

            rgba[0] = r;
            rgba[1] = g;
            rgba[2] = b;
            rgba[3] = a;
        }
    }

    fn upload_texture(
        &self,
        texture:
            &mut Texture<'_>,
    ) -> Result<(), String> {
        texture.with_lock(
            None,
            |texture_bytes, pitch| {
                // The CPU-side RGBA buffer is tightly packed: each row
                // contains exactly SCREEN_WIDTH * 4 pixel bytes and has no
                // padding between rows.
                let source_pitch =
                    SCREEN_WIDTH * 4;

                for y in
                    0..SCREEN_HEIGHT
                {
                    let source_start =
                        y * source_pitch;

                    let source_end =
                        source_start
                            + source_pitch;

                    let destination_start =
                        y * pitch;

                    // `pitch` is the distance from one texture row to the
                    // next. It may be larger than source_pitch because SDL
                    // can add padding to the destination texture row.
                    // Copy only the real pixel bytes; never copy padding
                    // into the source buffer or treat it as pixel data.
                    let destination_end =
                        destination_start
                            + source_pitch;

                    texture_bytes[
                        destination_start
                            ..destination_end
                    ]
                        .copy_from_slice(
                            &self.rgba_buffer[
                                source_start
                                    ..source_end
                            ],
                        );
                }
            },
        )
    }

    pub fn present(
        &mut self,
        texture:
            &mut Texture<'_>,
        framebuffer:
            &Framebuffer,
    ) -> Result<(), String> {
        self.convert_framebuffer(
            framebuffer,
        );

        self.upload_texture(
            texture,
        )?;

        self.canvas.clear();

        self.canvas
            .copy(
                texture,
                None,
                None,
            )?;

        self.canvas.present();

        Ok(())
    }

    pub fn poll_input(
        &mut self,
    ) -> FrontendInput {
        let mut quit =
            false;

        for event in
            self.event_pump
                .poll_iter()
        {
            match event {
                Event::Quit {
                    ..
                } => {
                    quit =
                        true;
                }

                Event::KeyDown {
                    keycode:
                        Some(
                            Keycode::Escape,
                        ),
                    ..
                } => {
                    quit =
                        true;
                }

                Event::KeyDown {
                    keycode:
                        Some(keycode),
                    repeat,
                    ..
                } => {
                    // SDL may emit repeated KeyDown events while a key is
                    // held. The first event already sets the persistent
                    // state to pressed, so game polling can observe it every
                    // frame without processing OS auto-repeat events.
                    if repeat {
                        continue;
                    }

                    if let Some(button) =
                        keycode_to_nes_button(
                            keycode,
                        )
                    {
                        self.controller_1_state
                            .set(
                                button,
                                true,
                            );
                    }
                }

                Event::KeyUp {
                    keycode:
                        Some(keycode),
                    ..
                } => {
                    // KeyUp represents the single pressed-to-released
                    // transition. The released state then persists until a
                    // new non-repeated KeyDown event arrives.
                    if let Some(button) =
                        keycode_to_nes_button(
                            keycode,
                        )
                    {
                        self.controller_1_state
                            .set(
                                button,
                                false,
                            );
                    }
                }

                _ => {}
            }
        }

        FrontendInput {
            quit,

            controller_1:
                self.controller_1_state,
        }
    }

//     pub fn should_quit(
//         &mut self,
//     ) -> bool {
//         for event in
//             self.event_pump
//                 .poll_iter()
//         {
//             match event {
//                 Event::Quit { .. }
//                 | Event::KeyDown {
//                     keycode:
//                         Some(
//                             Keycode::Escape,
//                         ),
//                     ..
//                 } =>
//                 {
//                     return true;
//                 }

//                 _ => {}
//             }
//         }

//         false
//     }
}



#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
)]
pub struct FrontendInput {
    quit: bool,

    controller_1:
        ControllerState,
}

impl FrontendInput {
    pub fn quit(
        &self,
    ) -> bool {
        self.quit
    }

    pub fn controller_1(
        &self,
    ) -> ControllerState {
        self.controller_1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keycode_to_nes_button_maps_supported_keys() {
        let mappings = [
            (Keycode::X, NesButton::A),
            (Keycode::Z, NesButton::B),
            (Keycode::LShift, NesButton::Select),
            (Keycode::RShift, NesButton::Select),
            (Keycode::Return, NesButton::Start),
            (Keycode::Up, NesButton::Up),
            (Keycode::Down, NesButton::Down),
            (Keycode::Left, NesButton::Left),
            (Keycode::Right, NesButton::Right),
        ];

        for (keycode, expected_button) in mappings {
            assert_eq!(
                SdlFrontend::keycode_to_nes_button(
                    keycode,
                ),
                Some(expected_button),
            );
        }
    }

    #[test]
    fn keycode_to_nes_button_rejects_unmapped_keys() {
        for keycode in [
            Keycode::Escape,
            Keycode::Space,
            Keycode::A,
        ] {
            assert_eq!(
                SdlFrontend::keycode_to_nes_button(
                    keycode,
                ),
                None,
            );
        }
    }
}
