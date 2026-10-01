pub const SCREEN_WIDTH: usize =
    256;

pub const SCREEN_HEIGHT: usize =
    240;

pub const FRAMEBUFFER_PIXEL_COUNT: usize =
    SCREEN_WIDTH * SCREEN_HEIGHT;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
)]
pub struct FramePixel {
    color_index: u8,
    emphasis: u8,
}

impl FramePixel {
    pub fn new(
        color_index: u8,
        emphasis: u8,
    ) -> Self {
        Self {
            color_index:
                color_index & 0x3F,

            emphasis:
                emphasis & 0x07,
        }
    }

    pub fn color_index(
        &self,
    ) -> u8 {
        self.color_index
    }

    pub fn emphasis(
        &self,
    ) -> u8 {
        self.emphasis
    }
}


#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
)]
pub struct Framebuffer {
    pixels:
        Vec<FramePixel>,
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Framebuffer {
    pub fn new() -> Self {
        Self {
            pixels:
                vec![
                    FramePixel::default();
                    FRAMEBUFFER_PIXEL_COUNT
                ],
        }
    }

    fn pixel_index(
        x: usize,
        y: usize,
    ) -> usize {
        y * SCREEN_WIDTH + x
    }

    pub fn set_pixel(
        &mut self,
        x: usize,
        y: usize,
        pixel: FramePixel,
    ) {
        debug_assert!(
            x < SCREEN_WIDTH
        );

        debug_assert!(
            y < SCREEN_HEIGHT
        );

        let index =
            Self::pixel_index(
                x,
                y,
            );

        self.pixels[index] =
            pixel;
    }

    pub fn pixels(
        &self,
    ) -> &[FramePixel] {
        &self.pixels
    }
}


#[cfg(test)]
mod tests {
    use super::Framebuffer;

    #[test]
    fn framebuffer_coordinate_to_linear_index() {
        assert_eq!(
            Framebuffer::pixel_index(
                0,
                0,
            ),
            0
        );

        assert_eq!(
            Framebuffer::pixel_index(
                255,
                0,
            ),
            255
        );

        assert_eq!(
            Framebuffer::pixel_index(
                0,
                1,
            ),
            256
        );

        assert_eq!(
            Framebuffer::pixel_index(
                255,
                239,
            ),
            61_439
        );
    }

}
