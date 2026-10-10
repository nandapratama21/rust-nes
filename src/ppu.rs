use crate::framebuffer::{
    FramePixel,
    Framebuffer,
};


// The PPU follows a raster-scan timing model, similar to an old television.
// A scanline is one horizontal sweep from left to right. Each dot is one
// PPU-clock step and represents the current horizontal position of that
// sweep. After dot 340, the PPU starts dot 0 of the next scanline.
//
// Not every dot produces a visible pixel. The visible picture uses the first
// 256 dots of visible scanlines; the remaining dots provide horizontal
// blanking and internal timing. Likewise, only scanlines 0..=239 are visible;
// the other scanlines are used for post-render, VBlank, and pre-render timing.
pub const NTSC_DOTS_PER_SCANLINE: u16 = 341;
pub const NTSC_SCANLINES_PER_FRAME: u16 = 262;

pub const NTSC_FIRST_VISIBLE_SCANLINE: u16 = 0;
pub const NTSC_LAST_VISIBLE_SCANLINE: u16 = 239;

pub const NTSC_POST_RENDER_SCANLINE: u16 = 240;

pub const NTSC_VBLANK_START_SCANLINE: u16 = 241;
pub const NTSC_VBLANK_END_SCANLINE: u16 = 260;

pub const NTSC_PRE_RENDER_SCANLINE: u16 = 261;

// On an odd frame with rendering enabled, dot 340 does not receive its own
// PPU clock in scanline 261. The decision/transition happens after dot 339 has been
// processed, so dot 340 is the skipped dot rather than a separately ticked
// position.
pub const NTSC_ODD_FRAME_SKIP_DOT: u16 = 339;

pub const VBLANK_EVENT_DOT: u16 = 1;

// STATUS is in PPUSTATUS in $2002
// Vblank set if scanline 241, dot 1 is reached, remember is zero-based,
// so scanline 241 is the 242nd scanline, and dot 1 is the second dot.
pub const STATUS_VBLANK: u8 = 0b1000_0000;

pub const STATUS_SPRITE_OVERFLOW: u8 =
    0b0010_0000;

pub const STATUS_SPRITE_ZERO_HIT: u8 =
    0b0100_0000;

// CTRL is in PPUCTRL in $2000
pub const CTRL_NMI_ENABLE: u8 = 0b1000_0000;
pub const CTRL_NAMETABLE_MASK: u8 =
    0b0000_0011;
pub const CTRL_VRAM_INCREMENT: u8 =
    0b0000_0100;

// PPUCTRL bit 3 selects the sprite pattern table in 8x8 mode:
// 0 = $0000, and 1 = $1000.
// In 8x16 mode, this bit is ignored. Instead, bit 0 of the sprite tile
// index selects $0000 or $1000 as the pattern table for the 8x16 sprite.
pub const CTRL_SPRITE_PATTERN_TABLE: u8 =
    0b0000_1000;

pub const CTRL_BACKGROUND_PATTERN_TABLE: u8 =
    0b0001_0000;

// PPUCTRL bit 5 selects the sprite height:
// 0 = 8x8 sprites; 1 = 8x16 sprites.
// In 8x16 mode, each sprite uses two vertically adjacent 8x8 pattern tiles.
// The tile index bit 0 selects the pattern table, while the remaining bits
// identify the 16-pixel-tall tile pair.
pub const CTRL_SPRITE_SIZE: u8 =
    0b0010_0000;

const SPRITE_ATTRIBUTE_PALETTE_MASK: u8 =
    0b0000_0011;

const SPRITE_ATTRIBUTE_PRIORITY: u8 =
    0b0010_0000;

const SPRITE_ATTRIBUTE_HORIZONTAL_FLIP: u8 =
    0b0100_0000;

const SPRITE_ATTRIBUTE_VERTICAL_FLIP: u8 =
    0b1000_0000;

// MASK_SHOW_SPRITES controls sprite rendering across the whole screen.
// MASK_SHOW_SPRITES_LEFT is a separate edge-mask control: when it is clear,
// sprites are hidden only in the leftmost eight pixels (x = 0..=7).
pub const MASK_SHOW_BACKGROUND_LEFT: u8 =
    0b0000_0010;

pub const MASK_SHOW_SPRITES_LEFT: u8 =
    0b0000_0100;

pub const MASK_SHOW_BACKGROUND: u8 = 0b0000_1000;

pub const MASK_SHOW_SPRITES: u8 = 0b0001_0000;

pub const MASK_GRAYSCALE: u8 = 0b0000_0001;

const MASK_EMPHASIS_BITS: u8 =
    0b1110_0000;

pub const MASK_EMPHASIZE_RED: u8 = 0b0010_0000;

pub const MASK_EMPHASIZE_GREEN: u8 = 0b0100_0000;

pub const MASK_EMPHASIZE_BLUE: u8 = 0b1000_0000;

const INTERNAL_VRAM_ADDRESS_MASK: u16 =
    0x7FFF;

// The internal scrolling registers v and t use the same 15-bit layout:
// fine Y in bits 14..12, nametable in bits 11..10, coarse Y in bits 9..5,
// and coarse X in bits 4..0. They have different roles: t is the temporary
// VRAM address configured through PPUSCROLL/PPUADDR, while v is the current
// VRAM address used by the PPU during rendering and updated as rendering
// advances. Fine X is stored separately in x, and w tracks whether the next
// PPUSCROLL/PPUADDR write is the first or second write.

const COARSE_X_MASK: u16 =
    0x001F;

const HORIZONTAL_SCROLL_BITS_MASK: u16 =
    0x041F;

// Coarse scrolling selects a tile, while fine scrolling selects a pixel
// position inside that tile. A tile is 8 pixels wide/high: coarse X/Y move
// between tiles, and fine X/Y provide the remaining 0..=7 pixel offset.

const COARSE_Y_MASK: u16 =
    0x03E0;

// The coarse Y bitfield can represent values 0..=31, even though the PPU's
// vertical increment logic treats values 29 and 31 specially during
// rendering.
// For vertical incrementing:
//   coarse Y 0..=28 -> increment coarse Y by one
//   coarse Y 29     -> wrap to 0 and toggle the vertical nametable bit
//   coarse Y 30     -> become 31
//   coarse Y 31     -> wrap to 0 without toggling the nametable bit
// Values 30 and 31 are valid internal states, but they are not additional
// visible tile rows. This is PPU scrolling behavior, not write validation.

const VERTICAL_SCROLL_BITS_MASK: u16 =
    0x7BE0;

const NAMETABLE_MASK: u16 =
    0x0C00;

const FINE_Y_MASK: u16 =
    0x7000;

const FINE_X_MASK: u8 =
    0x07;

const FINE_Y_VALUE_MASK: u8 =
    0x07;

const PPUADDR_HIGH_DATA_MASK: u8 =
    0x3F;

const INTERNAL_LOW_BYTE_MASK: u16 =
    0x00FF;

const INTERNAL_HIGH_7_BITS_MASK: u16 =
    0x7F00;

// Each sprite occupies four OAM bytes in this order:
// Y position, tile index, attributes, and X position.
// The Y byte is the sprite's vertical position value; a sprite with Y = 20
// begins on scanline 21. The X byte is the horizontal position of the
// sprite's left edge, so X = 50 begins at approximately pixel 50.
pub const OAM_SIZE: usize =
    256;

pub const SPRITE_COUNT: usize =
    64;

pub const OAM_BYTES_PER_SPRITE: usize =
    4;

const SPRITE_CLEAR_START_DOT: u16 =
    1;

const SPRITE_CLEAR_END_DOT: u16 =
    64;

const SPRITE_EVALUATION_START_DOT: u16 =
    65;

const SPRITE_EVALUATION_END_DOT: u16 =
    256;

const SPRITE_FETCH_START_DOT: u16 =
    257;

const SPRITE_FETCH_END_DOT: u16 =
    320;

const SPRITE_FETCH_SLOT_COUNT: usize =
    8;

const SPRITE_FETCH_DOTS_PER_SLOT: u16 =
    8;

// Bits 2-4 of the OAM attribute byte are not implemented by the PPU and
// read back as zero on PPU revisions that support OAM reads.
const OAM_ATTRIBUTE_UNUSED_BITS: u8 =
    0b0001_1100;

const OAM_ATTRIBUTE_STORED_BITS: u8 =
    !OAM_ATTRIBUTE_UNUSED_BITS;

pub const SECONDARY_OAM_SIZE: usize =
    32;

pub const SECONDARY_OAM_SPRITE_CAPACITY: usize =
    8;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
)]
pub struct CompositedPixel {
    source:
        PixelSource,

    palette_address:
        u16,
}

impl Default
    for CompositedPixel
{
    fn default() -> Self {
        Self {
            source:
                PixelSource::Backdrop,

            palette_address:
                0x3F00,
        }
    }
}

impl CompositedPixel {
    pub fn source(
        &self,
    ) -> PixelSource {
        self.source
    }

    pub fn palette_address(
        &self,
    ) -> u16 {
        self.palette_address
    }
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
)]
pub enum PixelSource {
    Backdrop,
    Background,
    Sprite,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
)]
pub struct BackgroundPixel {
    pattern: u8,
    palette: u8,
}

impl BackgroundPixel {
    pub fn pattern(
        &self,
    ) -> u8 {
        self.pattern
    }

    pub fn palette(
        &self,
    ) -> u8 {
        self.palette
    }

    pub fn is_transparent(
        &self,
    ) -> bool {
        self.pattern == 0
    }
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
)]
struct BackgroundFetchState {
    next_tile_id: u8,
    next_palette: u8,

    next_pattern_low: u8,
    next_pattern_high: u8,

    pattern_shift_low: u16,
    pattern_shift_high: u16,

    attribute_shift_low: u16,
    attribute_shift_high: u16,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
)]
pub struct SpritePixel {
    pattern: u8,
    palette: u8,

    behind_background: bool,
    is_sprite_zero: bool,

    source_unit: Option<u8>,
}

impl Default for SpritePixel {
    fn default() -> Self {
        Self {
            pattern: 0,
            palette: 0,

            behind_background: false,
            is_sprite_zero: false,

            source_unit: None,
        }
    }
}

impl SpritePixel {
    pub fn pattern(
        &self,
    ) -> u8 {
        self.pattern
    }

    pub fn palette(
        &self,
    ) -> u8 {
        self.palette
    }

    pub fn behind_background(
        &self,
    ) -> bool {
        self.behind_background
    }

    pub fn is_sprite_zero(
        &self,
    ) -> bool {
        self.is_sprite_zero
    }

    pub fn source_unit(
        &self,
    ) -> Option<u8> {
        self.source_unit
    }

    pub fn is_transparent(
        &self,
    ) -> bool {
        self.pattern == 0
    }
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
)]
struct SpriteOutputUnit {
    pattern_low: u8,
    pattern_high: u8,

    x_counter: u8,
    attributes: u8,

    active: bool,
    is_sprite_zero: bool,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
)]
struct SpriteFetchSlot {
    y: u8,
    tile: u8,
    attributes: u8,
    x: u8,

    pattern_low: u8,
    pattern_high: u8,

    active: bool,
    is_sprite_zero: bool,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
)]
struct SpriteEvaluationState {
    // Primary OAM sprite index currently being evaluated.
    // n = 0..63, and each sprite occupies four OAM bytes.
    n: u8,

    // Byte offset within the sprite selected by n:
    // 0 = Y, 1 = tile index, 2 = attributes, 3 = X.
    m: u8,

    secondary_addr: u8,

    secondary_full: bool,
    done: bool,

    overflow_tail_reads_remaining: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PpuEvents {
    vblank_started: bool,
    vblank_ended: bool,
    nmi_edge: bool,
    frame_ready: bool,
}

impl PpuEvents {
    pub fn vblank_started(&self) -> bool {
        self.vblank_started
    }

    pub fn vblank_ended(&self) -> bool {
        self.vblank_ended
    }

    pub fn nmi_edge(&self) -> bool {
        self.nmi_edge
    }

    pub fn frame_ready(&self) -> bool {
        self.frame_ready
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ppu {
    // These coordinates identify the next raster position that tick() will
    // process, not the position that was processed by the previous tick.
    // Horizontal raster position, from dot 0 through dot 340.
    dot: u16,
    // Vertical raster position, from scanline 0 through scanline 261.
    scanline: u16,
    frame: u64,

    // Internal scrolling/address registers:
    //
    // v = current VRAM address / rendering address.
    // t = temporary VRAM/scroll address, with the layout
    //     yyy NN YYYYY XXXXX. The same register can represent either
    //     scroll configuration built through PPUCTRL/PPUSCROLL or a direct
    //     VRAM address loaded through PPUADDR; its bit layout is unchanged,
    //     but the meaning depends on which register operation populated it.
    // x = fine X scroll, stored as xxx.
    // w = write toggle: 0 means the first write, and 1 means the second
    //     write to PPUSCROLL or PPUADDR.
    v: u16,
    t: u16,
    x: u8,
    // `w` selects the first or second write to the two-write PPUSCROLL
    // ($2005) and PPUADDR ($2006) ports. The first write stores the first
    // part of the scroll/address value and changes w from false to true;
    // the second write stores the remaining part and changes w back to
    // false. Reading PPUSTATUS ($2002) also resets w to false, allowing the
    // CPU to resynchronize the next write sequence as a first write.
    w: bool,

    data_read_buffer: u8,

    ctrl: u8,
    mask: u8,
    status: u8,

    oam: [u8; OAM_SIZE],
    oam_addr: u8,

    nmi_line_asserted: bool,

    secondary_oam:
    [u8; SECONDARY_OAM_SIZE],

    secondary_oam_sprite_count: u8,

    sprite_zero_in_secondary_oam: bool,

    oam_data_latch: u8,

    sprite_evaluation:
        SpriteEvaluationState,
    
    sprite_fetch_slots:
    [SpriteFetchSlot; SPRITE_FETCH_SLOT_COUNT],

    sprite_output_units:
    [SpriteOutputUnit;
        SPRITE_FETCH_SLOT_COUNT],

    current_sprite_pixel:
        SpritePixel,

    background:
        BackgroundFetchState,

    current_background_pixel:
        BackgroundPixel,
    
    current_composited_pixel:
        CompositedPixel,

    framebuffer:
        Framebuffer,
}

impl Default for Ppu {
    fn default() -> Self {
        Self::new()
    }
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            dot: 0,
            scanline: 0,
            frame: 0,

            v: 0,
            t: 0,
            x: 0,
            w: false,

            data_read_buffer: 0,

            ctrl: 0,
            mask: 0,
            status: 0,

            oam: [0; OAM_SIZE],
            oam_addr: 0,

            nmi_line_asserted: false,

            secondary_oam:
                [0xFF; SECONDARY_OAM_SIZE],

            secondary_oam_sprite_count:
                0,

            sprite_zero_in_secondary_oam:
                false,

            oam_data_latch: 0,

            sprite_evaluation:
                SpriteEvaluationState::default(),

            sprite_fetch_slots:
                [SpriteFetchSlot::default();
                    SPRITE_FETCH_SLOT_COUNT],

            sprite_output_units:
                [SpriteOutputUnit::default();
                    SPRITE_FETCH_SLOT_COUNT],
            
            current_sprite_pixel:
                SpritePixel::default(),
            
            background:
                BackgroundFetchState::default(),
            
            current_background_pixel:
                BackgroundPixel::default(),

            current_composited_pixel:
                CompositedPixel::default(),

            framebuffer:
                Framebuffer::new(),
        }
    }

    pub fn current_sprite_pixel(
        &self,
    ) -> SpritePixel {
        self.current_sprite_pixel
    }

    pub fn current_background_pixel(
        &self,
    ) -> BackgroundPixel {
        self.current_background_pixel
    }

    pub fn current_composited_pixel(
        &self,
    ) -> CompositedPixel {
        self.current_composited_pixel
    }

    pub fn framebuffer(
        &self,
    ) -> &Framebuffer {
        &self.framebuffer
    }

    fn apply_grayscale(
        &self,
        color_index: u8,
    ) -> u8 {
        if self.mask
            & MASK_GRAYSCALE
            != 0
        {
            color_index & 0x30
        } else {
            color_index & 0x3F
        }
    }

    fn color_emphasis(
        &self,
    ) -> u8 {
        (self.mask
            & MASK_EMPHASIS_BITS)
            >> 5
    }

    fn frame_pixel_from_composited<F>(
        &mut self,
        pixel: CompositedPixel,
        ppu_read: &mut F,
    ) -> FramePixel
    where
        F: FnMut(u16) -> u8,
    {
        // When rendering is disabled and v points into the palette range
        // ($3F00-$3FFF), the PPU can output the palette entry selected by v
        // instead of always outputting the backdrop entry at $3F00.
        let palette_value =
            ppu_read(pixel.palette_address())
                & 0x3F;

        let color_index =
            self.apply_grayscale(
                palette_value,
            );

        FramePixel::new(
            color_index,
            self.color_emphasis(),
        )
    }

    fn step_framebuffer<F>(
        &mut self,
        ppu_read: &mut F,
        events: &mut PpuEvents,
    )
    where
        F: FnMut(u16) -> u8,
    {
        let Some(x) =
            self.visible_screen_x()
        else {
            return;
        };

        let Some(y) =
            self.visible_screen_y()
        else {
            return;
        };

        let frame_pixel =
            self.frame_pixel_from_composited(
                self.current_composited_pixel,
                ppu_read,
            );

        self.framebuffer.set_pixel(
            usize::from(x),
            usize::from(y),
            frame_pixel,
        );

        if x == 255 && y == 239 {
            events.frame_ready = true;
        }
    }

    fn effective_background_pixel(
        &self,
        x: u16,
    ) -> BackgroundPixel {
        if !self.background_rendering_enabled() {
            return BackgroundPixel::default();
        }

        if x < 8
            && self.mask
                & MASK_SHOW_BACKGROUND_LEFT
                == 0
        {
            return BackgroundPixel::default();
        }

        self.current_background_pixel
    }

    fn effective_sprite_pixel(
        &self,
        x: u16,
    ) -> SpritePixel {
        if !self.sprite_rendering_enabled() {
            return SpritePixel::default();
        }

        if x < 8
            && self.mask
                & MASK_SHOW_SPRITES_LEFT
                == 0
        {
            return SpritePixel::default();
        }

        self.current_sprite_pixel
    }

    pub fn secondary_oam_byte(
        &self,
        index: usize,
    ) -> u8 {
        self.secondary_oam[index]
    }

    fn secondary_oam_sprite_base(
        slot: usize,
    ) -> usize {
        slot * OAM_BYTES_PER_SPRITE
    }

    pub fn secondary_oam_sprite_count(
        &self,
    ) -> u8 {
        self.secondary_oam_sprite_count
    }

    pub fn sprite_zero_in_secondary_oam(
        &self,
    ) -> bool {
        self.sprite_zero_in_secondary_oam
    }

    pub(crate) fn sprite_evaluation_primary_index(
        &self,
    ) -> usize {
        usize::from(
            self.sprite_evaluation.n,
        ) * OAM_BYTES_PER_SPRITE
            + usize::from(
                self.sprite_evaluation.m,
            )
    }

    fn begin_sprite_scanline(
        &mut self,
    ) {
        self.sprite_evaluation =
            SpriteEvaluationState::default();

        self.secondary_oam_sprite_count =
            0;

        self.sprite_zero_in_secondary_oam =
            false;
    }

    fn begin_sprite_evaluation(
        &mut self,
    ) {
        self.sprite_evaluation.n =
            0;

        self.sprite_evaluation.m =
            0;

        self.sprite_evaluation
            .secondary_addr =
            0;

        self.sprite_evaluation
            .secondary_full =
            false;

        self.sprite_evaluation.done =
            false;

        self.secondary_oam_sprite_count =
            0;

        self.sprite_zero_in_secondary_oam =
            false;
    }

    fn advance_sprite_evaluation_to_next_sprite(
        &mut self,
    ) {
        self.sprite_evaluation.m =
            0;

        if self.sprite_evaluation.n
            == (SPRITE_COUNT - 1) as u8
        {
            // n is a 6-bit conceptual counter.
            // After sprite 63, it wraps to 0.
            self.sprite_evaluation.n =
                0;

            self.sprite_evaluation.done =
                true;
        } else {
            self.sprite_evaluation.n +=
                1;
        }
    }

    fn sprite_evaluation_read_cycle(
        &mut self,
    ) {
        if self.sprite_evaluation.done {
            return;
        }

        let index =
            self.sprite_evaluation_primary_index();

        self.oam_data_latch =
            self.oam[index];
    }

    fn sprite_evaluation_write_cycle(
        &mut self,
    ) {
        if self.sprite_evaluation.done
        {
            return;
        }

        if self.sprite_evaluation
            .secondary_full
        {
            self.step_sprite_overflow_evaluation();

            return;
        }

        if self.sprite_evaluation.m == 0 {
            self.sprite_evaluation_write_y();
        } else {
            self.sprite_evaluation_write_remaining_byte();
        }
    }

    fn step_sprite_pipeline(
        &mut self,
    ) {
        // Sprite evaluation runs on visible scanlines only. It prepares
        // sprites for the following visible scanline; it does not run on
        // the pre-render scanline. The pre-render line still has sprite-fetch
        // activity, but that is a separate phase and is not modeled here.
        if !self.is_visible_scanline()
            || !self.rendering_enabled()
        {
            return;
        }

        match self.dot {
            SPRITE_CLEAR_START_DOT
                ..=SPRITE_CLEAR_END_DOT =>
            {
                self.step_secondary_oam_clear();
            }

            SPRITE_EVALUATION_START_DOT
                ..=SPRITE_EVALUATION_END_DOT =>
            {
                self.step_sprite_evaluation();
            }

            _ => {}
        }
    }

    fn sprite_fetch_slot_and_cycle(
        dot: u16,
    ) -> (usize, u8) {
        debug_assert!(
            (SPRITE_FETCH_START_DOT
                ..=SPRITE_FETCH_END_DOT)
                .contains(&dot)
        );

        let offset =
            dot - SPRITE_FETCH_START_DOT;

        let slot =
            usize::from(
                offset
                    / SPRITE_FETCH_DOTS_PER_SLOT,
            );

        let cycle =
            (offset
                % SPRITE_FETCH_DOTS_PER_SLOT)
                as u8
                + 1;

        (
            slot,
            cycle,
        )
    }

    fn sprite_fetch_read_secondary_oam(
        &mut self,
        slot: usize,
        cycle: u8,
    ) -> u8 {
        let base =
            Self::secondary_oam_sprite_base(
                slot,
            );

        let index =
            match cycle {
                1 => base,
                2 => base + 1,
                3 => base + 2,

                // X is read on cycle 4 and
                // repeatedly on cycles 5-8.
                4..=8 => base + 3,

                _ => unreachable!(),
            };

        let value =
            self.secondary_oam[index];

        self.oam_data_latch =
            value;

        value
    }

    // Sprite fetch performs two garbage nametable accesses before the two
    // sprite pattern accesses. This helper models their conceptual address.
    // The number and kind of garbage fetches are correct, but the exact
    // address phase is not yet claimed to be mapper-cycle-accurate because
    // background v transfer and fetch timing is not complete. For Mapper 0,
    // this address does not affect rendering.
    fn sprite_fetch_garbage_nametable_address(
        &self,
    ) -> u16 {
        0x2000
            | (self.v & 0x0FFF)
    }

    fn begin_sprite_fetch_slot(
        &mut self,
        slot: usize,
    ) {
        self.sprite_fetch_slots[
            slot
        ] = SpriteFetchSlot::default();

        // Sprite fetch bus activity also occurs on the pre-render scanline,
        // but sprite evaluation does not. In the current model, do not let
        // stale secondary-OAM data become an active sprite for scanline 0.
        // The fetch cadence still runs there; only the render slot is marked
        // inactive.
        let active =
            self.is_visible_scanline()
                && slot
                    < usize::from(
                        self.secondary_oam_sprite_count,
                    );

        self.sprite_fetch_slots[
            slot
        ]
            .active =
            active;

        // Under the current aligned-secondary-OAM model, sprite 0, when
        // selected, is always the first selected sprite.
        self.sprite_fetch_slots[
            slot
        ]
            .is_sprite_zero =
            active
                && slot == 0
                && self.sprite_zero_in_secondary_oam;
    }

    fn load_sprite_output_unit(
        &mut self,
        slot: usize,
    ) {
        let fetched =
            self.sprite_fetch_slots[
                slot
            ];

        let horizontal_flip =
            fetched.attributes
                & SPRITE_ATTRIBUTE_HORIZONTAL_FLIP
                != 0;

        let pattern_low =
            if horizontal_flip {
                fetched.pattern_low
                    .reverse_bits()
            } else {
                fetched.pattern_low
            };

        let pattern_high =
            if horizontal_flip {
                fetched.pattern_high
                    .reverse_bits()
            } else {
                fetched.pattern_high
            };

        self.sprite_output_units[
            slot
        ] = SpriteOutputUnit {
            pattern_low,
            pattern_high,
            x_counter: fetched.x,
            attributes: fetched.attributes,
            active: fetched.active,
            is_sprite_zero: fetched.is_sprite_zero,
        };
    }

    fn sprite_pixel_from_unit(
        &self,
        unit_index: usize,
    ) -> SpritePixel {
        let unit =
            self.sprite_output_units[
                unit_index
            ];

        if !unit.active
            || unit.x_counter != 0
        {
            return SpritePixel::default();
        }

        let low_bit =
            (unit.pattern_low >> 7)
                & 0x01;

        let high_bit =
            (unit.pattern_high >> 7)
                & 0x01;

        let pattern =
            low_bit
                | (high_bit << 1);

        if pattern == 0 {
            return SpritePixel::default();
        }

        SpritePixel {
            pattern,
            palette:
                unit.attributes
                    & SPRITE_ATTRIBUTE_PALETTE_MASK,
            behind_background:
                unit.attributes
                    & SPRITE_ATTRIBUTE_PRIORITY
                    != 0,
            is_sprite_zero:
                unit.is_sprite_zero,
            source_unit:
                Some(unit_index as u8),
        }
    }

    fn advance_sprite_output_units(
        &mut self,
    ) {
        for unit in
            &mut self.sprite_output_units
        {
            if unit.x_counter != 0 {
                unit.x_counter =
                    unit.x_counter
                        .wrapping_sub(1);
            } else {
                unit.pattern_low <<= 1;
                unit.pattern_high <<= 1;
            }
        }
    }

    fn select_sprite_pixel(
        &self,
    ) -> SpritePixel {
        // Lower-numbered output units have higher sprite-vs-sprite
        // priority. This comes from OAM order and is applied before
        // the sprite/background priority bit is considered.
        for unit_index in
            0..SPRITE_FETCH_SLOT_COUNT
        {
            let pixel =
                self.sprite_pixel_from_unit(
                    unit_index,
                );

            if !pixel.is_transparent() {
                return pixel;
            }
        }

        SpritePixel::default()
    }

    fn step_sprite_output(
        &mut self,
    ) {
        // Prevent stale output outside a visible pixel dot.
        self.current_sprite_pixel =
            SpritePixel::default();

        if !self.is_visible_scanline() {
            return;
        }

        if !(1..=256)
            .contains(&self.dot)
        {
            return;
        }

        if !self.rendering_enabled() {
            return;
        }

        let raw_pixel =
            self.select_sprite_pixel();

        // Internal sprite units can still advance
        // when rendering machinery is running,
        // but the sprite layer itself is gated by
        // PPUMASK's sprite-enable bit.
        if self.sprite_rendering_enabled() {
            self.current_sprite_pixel =
                raw_pixel;
        }

        self.advance_sprite_output_units();
    }

    pub fn sprite_palette_address(
        pixel: SpritePixel,
    ) -> Option<u16> {
        if pixel.is_transparent() {
            return None;
        }

        Some(
            0x3F10
                + u16::from(
                    pixel.palette(),
                ) * 4
                + u16::from(
                    pixel.pattern(),
                ),
        )
    }

    pub fn background_palette_address(
        pixel: BackgroundPixel,
    ) -> Option<u16> {
        if pixel.is_transparent() {
            return None;
        }

        Some(
            0x3F00
                + u16::from(
                    pixel.palette(),
                ) * 4
                + u16::from(
                    pixel.pattern(),
                ),
        )
    }

    fn step_sprite_fetch<F>(
        &mut self,
        ppu_read: &mut F,
    ) where
        F: FnMut(u16) -> u8,
    {
        if !self.rendering_enabled()
        {
            return;
        }

        if !(
            self.is_visible_scanline()
                || self.is_pre_render_scanline()
        ) {
            return;
        }

        if !(SPRITE_FETCH_START_DOT
            ..=SPRITE_FETCH_END_DOT)
            .contains(&self.dot)
        {
            return;
        }

        let (
            slot,
            cycle,
        ) =
            Self::sprite_fetch_slot_and_cycle(
                self.dot,
            );

        if cycle == 1 {
            self.begin_sprite_fetch_slot(
                slot,
            );
        }

        let oam_value =
            self.sprite_fetch_read_secondary_oam(
                slot,
                cycle,
            );

        match cycle {
            1 => {
                self.sprite_fetch_slots[slot]
                    .y = oam_value;
            }

            2 => {
                self.sprite_fetch_slots[slot]
                    .tile = oam_value;

                let garbage_address =
                    self.sprite_fetch_garbage_nametable_address();

                let _ = ppu_read(
                    garbage_address,
                );
            }

            3 => {
                self.sprite_fetch_slots[slot]
                    .attributes = oam_value;
            }

            4 => {
                self.sprite_fetch_slots[slot]
                    .x = oam_value;

                let garbage_address =
                    self.sprite_fetch_garbage_nametable_address();

                let _ = ppu_read(
                    garbage_address,
                );
            }

            5 => {
                // First half of pattern-low fetch.
                // OAM side keeps reading X.
            }

            6 => {
                let sprite =
                    self.sprite_fetch_slots[slot];

                let address =
                    self.sprite_pattern_low_address(
                        sprite.y,
                        sprite.tile,
                        sprite.attributes,
                    );

                let pattern =
                    ppu_read(address);

                self.sprite_fetch_slots[slot]
                    .pattern_low =
                    if sprite.active {
                        pattern
                    } else {
                        0
                    };
            }

            7 => {
                // First half of pattern-high fetch.
            }

            8 => {
                let sprite =
                    self.sprite_fetch_slots[slot];

                let address =
                    self.sprite_pattern_high_address(
                        sprite.y,
                        sprite.tile,
                        sprite.attributes,
                    );

                let pattern =
                    ppu_read(address);

                self.sprite_fetch_slots[slot]
                    .pattern_high =
                    if sprite.active {
                        pattern
                    } else {
                        0
                    };

                self.load_sprite_output_unit(
                    slot,
                );
            }

            _ => unreachable!(),
        }
    }

    pub fn fetched_sprite_pattern_low(
        &self,
        slot: usize,
    ) -> u8 {
        self.sprite_fetch_slots[
            slot
        ]
            .pattern_low
    }

    pub fn fetched_sprite_pattern_high(
        &self,
        slot: usize,
    ) -> u8 {
        self.sprite_fetch_slots[
            slot
        ]
            .pattern_high
    }

    pub fn fetched_sprite_active(
        &self,
        slot: usize,
    ) -> bool {
        self.sprite_fetch_slots[
            slot
        ]
            .active
    }

    fn sprite_fetch_row(
        &self,
        sprite_y: u8,
        attributes: u8,
    ) -> u8 {
        let height =
            self.sprite_height() as u8;

        // For valid selected sprites this is
        // already within 0..height.
        //
        // Masking also gives us deterministic
        // behavior for empty fetch slots.
        let mut row =
            (
                self.scanline as u8
            )
                .wrapping_sub(
                    sprite_y,
                )
                & (height - 1);

        if attributes
            & SPRITE_ATTRIBUTE_VERTICAL_FLIP
            != 0
        {
            row =
                (height - 1)
                    - row;
        }

        row
    }

    fn sprite_pattern_low_address_8x8(
        &self,
        tile: u8,
        row: u8,
    ) -> u16 {
        let pattern_table_base =
            if self.ctrl
                & CTRL_SPRITE_PATTERN_TABLE
                != 0
            {
                0x1000
            } else {
                0x0000
            };

        pattern_table_base
            + u16::from(tile) * 16
            + u16::from(row)
    }

    fn sprite_pattern_low_address_8x16(
        &self,
        tile: u8,
        row: u8,
    ) -> u16 {
        let pattern_table_base =
            if tile & 0x01 != 0 {
                0x1000
            } else {
                0x0000
            };

        let top_tile =
            tile & 0xFE;

        let tile_offset =
            row / 8;

        let fine_y =
            row & 0x07;

        let selected_tile =
            top_tile
                .wrapping_add(
                    tile_offset,
                );

        pattern_table_base
            + u16::from(
                selected_tile,
            ) * 16
            + u16::from(
                fine_y,
            )
    }

    fn sprite_pattern_low_address(
        &self,
        y: u8,
        tile: u8,
        attributes: u8,
    ) -> u16 {
        let row =
            self.sprite_fetch_row(
                y,
                attributes,
            );

        if self.sprite_height() == 16 {
            self.sprite_pattern_low_address_8x16(
                tile,
                row,
            )
        } else {
            self.sprite_pattern_low_address_8x8(
                tile,
                row,
            )
        }
    }

    fn sprite_pattern_high_address(
        &self,
        y: u8,
        tile: u8,
        attributes: u8,
    ) -> u16 {
        self.sprite_pattern_low_address(
            y,
            tile,
            attributes,
        ) + 8
    }

    pub fn dot(&self) -> u16 {
        self.dot
    }

    pub fn scanline(&self) -> u16 {
        self.scanline
    }

    pub fn frame(&self) -> u64 {
        self.frame
    }

    pub fn status(&self) -> u8 {
        self.status
    }

    pub fn mask(&self) -> u8 {
        self.mask
    }

    pub fn ctrl(&self) -> u8 {
        self.ctrl
    }

    pub fn data_read_buffer(
        &self,
    ) -> u8 {
        self.data_read_buffer
    }

    pub fn oam_addr(
        &self,
    ) -> u8 {
        self.oam_addr
    }

    pub fn oam_byte(
    &self,
        index: u8,
    ) -> u8 {
        self.oam[
            usize::from(index)
        ]
    }

    pub fn write_oam_addr(
        &mut self,
        value: u8,
    ) {
        self.oam_addr =
            value;
    }

    pub fn read_oam_data(
        &self,
    ) -> u8 {
        self.oam[
            usize::from(
                self.oam_addr,
            )
        ]
    }

    pub fn write_oam_data(
        &mut self,
        value: u8,
    ) {
        let address = self.oam_addr;

        let index =
            usize::from(
                self.oam_addr,
            );

        self.oam[index] =
            Self::normalize_oam_value(
                address,
                value,
            );

        self.oam_addr =
            self.oam_addr
                .wrapping_add(1);
    }

    fn normalize_oam_value(
        index: u8,
        value: u8,
    ) -> u8 {
        if Self::is_oam_attribute_byte(
            index,
        ) {
            value
                & OAM_ATTRIBUTE_STORED_BITS
        } else {
            value
        }
    }

    fn clear_secondary_oam(
        &mut self,
    ) {
        self.secondary_oam.fill(
            0xFF,
        );

        self.secondary_oam_sprite_count =
            0;

        self.sprite_zero_in_secondary_oam =
            false;
    }

    fn sprite_in_range_for_next_scanline(
        evaluation_scanline: u16,
        sprite_y: u8,
        sprite_height: u16,
    ) -> bool {
        let row =
            i32::from(
                evaluation_scanline,
            )
            - i32::from(
                sprite_y,
            );

        row >= 0
            && row
                < i32::from(
                    sprite_height,
                )
    }

    fn copy_sprite_to_secondary_oam(
        &mut self,
        sprite_index: u8,
    ) {
        if usize::from(
            self.secondary_oam_sprite_count,
        ) >= SECONDARY_OAM_SPRITE_CAPACITY
        {
            return;
        }

        let source =
            usize::from(sprite_index)
                * OAM_BYTES_PER_SPRITE;

        let destination =
            usize::from(
                self.secondary_oam_sprite_count,
            ) * OAM_BYTES_PER_SPRITE;

        let sprite = [
            self.oam[source],
            self.oam[source + 1],
            self.oam[source + 2],
            self.oam[source + 3],
        ];

        self.secondary_oam[
            destination
                ..destination
                    + OAM_BYTES_PER_SPRITE
        ]
            .copy_from_slice(
                &sprite,
            );

        if sprite_index == 0 {
            self.sprite_zero_in_secondary_oam =
                true;
        }

        self.secondary_oam_sprite_count +=
            1;
    }

    fn step_secondary_oam_clear(
        &mut self,
    ) {
        // Secondary OAM clear runs on dots 1..=64.
        // Each odd dot loads $FF into the latch, and each even dot writes
        // that latch value into the next secondary OAM byte.
        if self.dot
            == SPRITE_CLEAR_START_DOT
        {
            self.begin_sprite_scanline();

            self.sprite_evaluation
                .secondary_addr = 0;
        }

        if self.dot & 1 == 1 {
            // Odd dot:
            // internal OAM output is forced to $FF.
            self.oam_data_latch =
                0xFF;
        } else {
            // Even dot:
            // write latch to secondary OAM.
            let address =
                usize::from(
                    self.sprite_evaluation
                        .secondary_addr,
                );

            if address
                < SECONDARY_OAM_SIZE
            {
                self.secondary_oam[address] =
                    self.oam_data_latch;

                self.sprite_evaluation
                    .secondary_addr += 1;
            }
        }
    }

    fn step_sprite_evaluation(
        &mut self,
    ) {
        // Sprite evaluation runs on dots 65..=256.
        // Odd dots read a byte from primary OAM into the latch; even dots
        // process that latched byte and write it to secondary OAM when needed.
        if self.dot
            == SPRITE_EVALUATION_START_DOT
        {
            self.begin_sprite_evaluation();
        }

        if self.sprite_evaluation.done
        {
            return;
        }

        if self.dot & 1 == 1 {
            self.sprite_evaluation_read_cycle();
        } else {
            self.sprite_evaluation_write_cycle();
        }
    }

    fn sprite_evaluation_write_y(
        &mut self,
    ) {
        let secondary_address =
            usize::from(
                self.sprite_evaluation
                    .secondary_addr,
            );

        // Hardware attempts to write the candidate Y
        // into the next free secondary OAM byte.
        if secondary_address
            < SECONDARY_OAM_SIZE
        {
            self.secondary_oam[
                secondary_address
            ] =
                self.oam_data_latch;
        }

        let in_range =
            Self::sprite_in_range_for_next_scanline(
                self.scanline,
                self.oam_data_latch,
                self.sprite_height(),
            );

        if in_range {
            if self.sprite_evaluation.n == 0 {
                self.sprite_zero_in_secondary_oam =
                    true;
            }

            // Keep the candidate Y.
            self.sprite_evaluation
                .secondary_addr += 1;

            // Next byte = tile.
            self.sprite_evaluation.m =
                1;
        } else {
            // Do NOT advance secondary_addr.
            //
            // The next candidate Y will overwrite
            // this same byte.
            self.advance_sprite_evaluation_to_next_sprite();
        }
    }

    fn sprite_evaluation_write_remaining_byte(
        &mut self,
    ) {
        let secondary_address =
            usize::from(
                self.sprite_evaluation
                    .secondary_addr,
            );

        if secondary_address
            < SECONDARY_OAM_SIZE
        {
            self.secondary_oam[
                secondary_address
            ] =
                self.oam_data_latch;

            self.sprite_evaluation
                .secondary_addr += 1;
        }

        if self.sprite_evaluation.m
            == 3
        {
            // X byte completed:
            // one complete sprite is now in OAM2.
            self.secondary_oam_sprite_count +=
                1;

            self.advance_sprite_evaluation_to_next_sprite();

            if usize::from(
                self.secondary_oam_sprite_count,
            )
                >= SECONDARY_OAM_SPRITE_CAPACITY
            {
                self.sprite_evaluation
                    .secondary_full =
                    true;
            }
        } else {
            self.sprite_evaluation.m +=
                1;
        }
    }

    pub(crate) fn evaluate_sprites_for_next_scanline(
        &mut self,
        evaluation_scanline: u16,
    ) {
        // Hardware only performs sprite evaluation
        // on visible scanlines while rendering is active.
        if evaluation_scanline
            > NTSC_LAST_VISIBLE_SCANLINE
            || !self.rendering_enabled()
        {
            return;
        }

        self.clear_secondary_oam();

        let sprite_height =
            self.sprite_height();

        for sprite_index in
            0..SPRITE_COUNT
        {
            let source =
                sprite_index
                    * OAM_BYTES_PER_SPRITE;

            let sprite_y =
                self.oam[source];

            if !Self::sprite_in_range_for_next_scanline(
                evaluation_scanline,
                sprite_y,
                sprite_height,
            ) {
                continue;
            }

            if usize::from(
                self.secondary_oam_sprite_count,
            ) >= SECONDARY_OAM_SPRITE_CAPACITY
            {
                break;
            }

            self.copy_sprite_to_secondary_oam(
                sprite_index as u8,
            );
        }
    }

    fn increment_sprite_overflow_diagonal(
        &mut self,
    ) {
        self.sprite_evaluation.n =
            self.sprite_evaluation
                .n
                .wrapping_add(1)
                & 0x3F;

        self.sprite_evaluation.m =
            self.sprite_evaluation
                .m
                .wrapping_add(1)
                & 0x03;

        if self.sprite_evaluation.n
            == 0
        {
            self.sprite_evaluation.done =
                true;
        }
    }

    fn overflow_candidate_in_range(
        &self,
    ) -> bool {
        Self::sprite_in_range_for_next_scanline(
            self.scanline,
            self.oam_data_latch,
            self.sprite_height(),
        )
    }

    fn sprite_overflow_check_cycle(
        &mut self,
    ) {
        let in_range =
            self.overflow_candidate_in_range();

        if in_range {
            self.set_sprite_overflow_flag(
                true,
            );

            // Hardware proceeds through the
            // following OAM bytes before resuming
            // overflow scanning.
            self.sprite_evaluation
                .overflow_tail_reads_remaining =
                3;

            self.increment_sprite_evaluation_sequential();
        } else {
            // The famous hardware bug:
            // increment n and m independently.
            self.increment_sprite_overflow_diagonal();
        }
    }

    fn sprite_overflow_tail_cycle(
        &mut self,
    ) {
        if self.sprite_evaluation
            .overflow_tail_reads_remaining
            == 0
        {
            return;
        }

        self.sprite_evaluation
            .overflow_tail_reads_remaining -=
            1;

        self.increment_sprite_evaluation_sequential();
    }

    fn step_sprite_overflow_evaluation(
        &mut self,
    ) {
        if self.sprite_evaluation.done {
            return;
        }

        if self.sprite_evaluation
            .overflow_tail_reads_remaining
            != 0
        {
            self.sprite_overflow_tail_cycle();
        } else {
            self.sprite_overflow_check_cycle();
        }
    }

    fn increment_sprite_evaluation_sequential(
        &mut self,
    ) {
        self.sprite_evaluation.m +=
            1;

        if self.sprite_evaluation.m
            >= OAM_BYTES_PER_SPRITE as u8
        {
            self.sprite_evaluation.m =
                0;

            self.sprite_evaluation.n =
                self.sprite_evaluation
                    .n
                    .wrapping_add(1)
                    & 0x3F;

            if self.sprite_evaluation.n
                == 0
            {
                self.sprite_evaluation.done =
                    true;
            }
        }
    }

    fn is_oam_attribute_byte(
        index: u8,
    ) -> bool {
        // Each sprite occupies four OAM bytes; the attribute byte is at
        // offset 2, so indices 2, 6, 10, and so on are attribute bytes.
        index & 0x03
            == 0x02
    }

    pub(crate) fn replace_data_read_buffer(
        &mut self,
        value: u8,
    ) -> u8 {
        let old =
            self.data_read_buffer;

        self.data_read_buffer =
            value;

        old
    }

    pub(crate) fn set_data_read_buffer(
        &mut self,
        value: u8,
    ) {
        self.data_read_buffer =
            value;
    }

    fn update_t_nametable_bits(
        &mut self,
        ctrl_value: u8,
    ) {
        let nametable_bits =
            u16::from(
                ctrl_value
                    & CTRL_NAMETABLE_MASK,
            ) << 10;

        self.t =
            (self.t & !NAMETABLE_MASK)
            | nametable_bits;

        self.t &=
            INTERNAL_VRAM_ADDRESS_MASK;
    }

    pub fn current_vram_address(
        &self,
    ) -> u16 {
        self.v
    }

    pub(crate) fn ppudata_address(
        &self,
    ) -> u16 {
        // Outside active rendering, a $2007 access increments v by 1 or 32.
        // During a visible or pre-render scanline, when background or sprite
        // rendering is enabled, $2007 instead triggers the PPU's horizontal
        // and vertical scrolling increments on v. The increment bit does not
        // determine that rendering-time behavior.
        self.v & 0x3FFF
    }

    fn should_set_sprite_zero_hit(
        &self,
        x: u16,
        background: BackgroundPixel,
        sprite: SpritePixel,
    ) -> bool {
        if self.sprite_zero_hit_flag() {
            return false;
        }

        if x == 255 {
            return false;
        }

        if background.is_transparent()
            || sprite.is_transparent()
        {
            return false;
        }

        if !sprite.is_sprite_zero() {
            return false;
        }

        true
    }

    fn composite_pixels(
        &self,
        background:
            BackgroundPixel,
        sprite:
            SpritePixel,
    ) -> CompositedPixel {
        let bg_opaque =
            !background.is_transparent();

        let sprite_opaque =
            !sprite.is_transparent();

        match (
            bg_opaque,
            sprite_opaque,
        ) {
            (false, false) => {
                CompositedPixel::default()
            }

            (true, false) => {
                CompositedPixel {
                    source:
                        PixelSource::Background,

                    palette_address:
                        Self::background_palette_address(
                            background,
                        )
                        .expect(
                            "opaque BG should have palette",
                        ),
                }
            }

            (false, true) => {
                CompositedPixel {
                    source:
                        PixelSource::Sprite,

                    palette_address:
                        Self::sprite_palette_address(
                            sprite,
                        )
                        .expect(
                            "opaque sprite should have palette",
                        ),
                }
            }

            (true, true) => {
                if sprite.behind_background() {
                    CompositedPixel {
                        source:
                            PixelSource::Background,

                        palette_address:
                            Self::background_palette_address(
                                background,
                            )
                            .unwrap(),
                    }
                } else {
                    CompositedPixel {
                        source:
                            PixelSource::Sprite,

                        palette_address:
                            Self::sprite_palette_address(
                                sprite,
                            )
                            .unwrap(),
                    }
                }
            }
        }
    }

    fn background_nametable_address(
        &self,
    ) -> u16 {
        0x2000
            | (self.v & 0x0FFF)
    }

    fn background_attribute_address(
        &self,
    ) -> u16 {
        0x23C0
            | (self.v & 0x0C00)
            | ((self.v >> 4) & 0x0038)
            | ((self.v >> 2) & 0x0007)
    }

    fn background_pattern_low_address(
        &self,
    ) -> u16 {
        let base =
            if self.ctrl
                & CTRL_BACKGROUND_PATTERN_TABLE
                != 0
            {
                0x1000
            } else {
                0x0000
            };

        let fine_y =
            (self.v >> 12) & 0x0007;

        base
            + u16::from(
                self.background.next_tile_id,
            ) * 16
            + fine_y
    }

    fn background_pattern_high_address(
        &self,
    ) -> u16 {
        self.background_pattern_low_address()
            + 8
    }

    fn is_background_fetch_window(
        &self,
    ) -> bool {
        (1..=256)
            .contains(&self.dot)
            || (321..=336)
                .contains(&self.dot)
    }

    fn should_shift_background_shifters(
        &self,
    ) -> bool {
        (2..=257)
            .contains(&self.dot)
            || (322..=337)
                .contains(&self.dot)
    }

    fn should_load_background_shifters(
        &self,
    ) -> bool {
        (
            (9..=257)
                .contains(&self.dot)
            && (self.dot - 1) % 8 == 0
        )
            || (
                (329..=337)
                    .contains(&self.dot)
                && (self.dot - 1) % 8 == 0
            )
    }

    fn background_fetch_cycle(
        &self,
    ) -> u8 {
        (((self.dot - 1) & 0x07)
            + 1) as u8
    }

    fn step_pixel_compositor(
        &mut self,
    ) {
        self.current_composited_pixel =
            CompositedPixel::default();

        let Some(x) =
            self.visible_screen_x()
        else {
            return;
        };

        let background =
            self.effective_background_pixel(
                x,
            );

        let sprite =
            self.effective_sprite_pixel(
                x,
            );

        if self.should_set_sprite_zero_hit(
            x,
            background,
            sprite,
        ) {
            self.set_sprite_zero_hit_flag(
                true,
            );
        }

        self.current_composited_pixel =
            self.composite_pixels(
                background,
                sprite,
            );
    }

    fn step_background_output(
        &mut self,
    ) {
        self.current_background_pixel =
            BackgroundPixel::default();

        if !self.is_visible_scanline() {
            return;
        }

        if !(1..=256)
            .contains(&self.dot)
        {
            return;
        }

        if !self.background_rendering_enabled() {
            return;
        }

        self.current_background_pixel =
            self.background_pixel_from_shifters();
    }

    fn step_background_fetch<F>(
        &mut self,
        ppu_read: &mut F,
    )
    where
        F: FnMut(u16) -> u8,
    {
        if !self.rendering_enabled() {
            return;
        }

        if !(
            self.is_visible_scanline()
            || self.is_pre_render_scanline()
        ) {
            return;
        }

        if !self.is_background_fetch_window() {
            return;
        }

        let cycle =
            self.background_fetch_cycle();

        match cycle {
            2 => {
                let address =
                    self.background_nametable_address();

                self.background.next_tile_id =
                    ppu_read(address);
            }

            4 => {
                let address =
                    self.background_attribute_address();

                let raw_attribute =
                    ppu_read(address);

                self.background.next_palette =
                    self.background_palette_from_attribute(
                        raw_attribute,
                    );
            }

            6 => {
                let address =
                    self.background_pattern_low_address();

                self.background.next_pattern_low =
                    ppu_read(address);
            }

            8 => {
                let address =
                    self.background_pattern_high_address();

                self.background.next_pattern_high =
                    ppu_read(address);

                self.increment_coarse_x();
            }

            _ => {}
        }
    }

    fn step_background_extra_nametable_fetch<F>(
        &mut self,
        ppu_read: &mut F,
    )
    where
        F: FnMut(u16) -> u8,
    {
        if !self.rendering_enabled() {
            return;
        }

        if !(
            self.is_visible_scanline()
            || self.is_pre_render_scanline()
        ) {
            return;
        }

        if self.dot == 338
            || self.dot == 340
        {
            let address =
                self.background_nametable_address();

            let _ = ppu_read(address);
        }
    }

    fn step_background_shifter_load(
        &mut self,
    ) {
        if !self.rendering_enabled() {
            return;
        }

        if !(
            self.is_visible_scanline()
            || self.is_pre_render_scanline()
        ) {
            return;
        }

        if self.should_load_background_shifters() {
            self.load_background_shifters();
        }
    }

    fn step_background_shifters(
        &mut self,
    ) {
        if !self.rendering_enabled() {
            return;
        }

        if !(
            self.is_visible_scanline()
            || self.is_pre_render_scanline()
        ) {
            return;
        }

        if self.should_shift_background_shifters() {
            self.shift_background_shifters();
        }

        if self.should_load_background_shifters() {
            self.load_background_shifters();
        }
    }

    fn step_background_pipeline<F>(
        &mut self,
        ppu_read: &mut F,
    )
    where
        F: FnMut(u16) -> u8,
    {
        if !self.rendering_enabled() {
            return;
        }

        if !(
            self.is_visible_scanline()
            || self.is_pre_render_scanline()
        ) {
            return;
        }

        self.step_background_shifters();

        self.step_background_fetch(
            ppu_read,
        );

        self.step_render_scroll_address();

        self.step_background_extra_nametable_fetch(
            ppu_read,
        );
    }

    fn load_background_shifters(
        &mut self,
    ) {
        self.background.pattern_shift_low =
            (self.background.pattern_shift_low
                & 0xFF00)
            | u16::from(
                self.background.next_pattern_low,
            );

        self.background.pattern_shift_high =
            (self.background.pattern_shift_high
                & 0xFF00)
            | u16::from(
                self.background.next_pattern_high,
            );

        let attribute_low =
            if self.background.next_palette
                & 0x01
                != 0
            {
                0x00FF
            } else {
                0x0000
            };

        let attribute_high =
            if self.background.next_palette
                & 0x02
                != 0
            {
                0x00FF
            } else {
                0x0000
            };

        self.background.attribute_shift_low =
            (self.background.attribute_shift_low
                & 0xFF00)
            | attribute_low;

        self.background.attribute_shift_high =
            (self.background.attribute_shift_high
                & 0xFF00)
            | attribute_high;
    }

    fn shift_background_shifters(
        &mut self,
    ) {
        self.background.pattern_shift_low <<=
            1;

        self.background.pattern_shift_high <<=
            1;

        self.background.attribute_shift_low <<=
            1;

        self.background.attribute_shift_high <<=
            1;
    }

    fn background_pixel_from_shifters(
        &self,
    ) -> BackgroundPixel {
        // The shifters contain the current and upcoming tile data. The
        // fine-X scroll selects which bit position is output for this pixel.
        // Pattern plane 0 supplies the low pixel bit, while pattern plane 1
        // supplies the high pixel bit; together they form a 2-bit pattern
        // index in the range 0..=3.
        // `u8::from(bool)` deliberately produces 0 or 1, not 0x00 or 0xFF:
        // these locals represent one extracted pattern bit, not a full byte.
        let mask =
            0x8000u16
                >> self.x;

        let pattern_low =
            u8::from(
                self.background
                    .pattern_shift_low
                    & mask
                    != 0,
            );

        let pattern_high =
            u8::from(
                self.background
                    .pattern_shift_high
                    & mask
                    != 0,
            );

        let attribute_low =
            u8::from(
                self.background
                    .attribute_shift_low
                    & mask
                    != 0,
            );

        let attribute_high =
            u8::from(
                self.background
                    .attribute_shift_high
                    & mask
                    != 0,
            );

        // The two attribute shifters were expanded to repeated bits when the
        // next tile was loaded. Their selected bits form the 2-bit background
        // palette ID for this pixel.
        BackgroundPixel {
            pattern:
                pattern_low
                    | (pattern_high << 1),

            palette:
                attribute_low
                    | (attribute_high << 1),
        }
    }

    fn background_palette_from_attribute(
        &self,
        attribute: u8,
    ) -> u8 {
        let shift =
            (((self.v >> 4) & 0x04)
                | (self.v & 0x02))
                as u8;

        (attribute >> shift)
            & 0x03
    }

    pub fn vram_address_increment(
        &self,
    ) -> u16 {
        if self.ctrl
            & CTRL_VRAM_INCREMENT
            != 0
        {
            32
        } else {
            1
        }
    }

    pub fn sprite_height(
        &self,
    ) -> u16 {
        if self.ctrl
            & CTRL_SPRITE_SIZE
            != 0
        {
            16
        } else {
            8
        }
    }

    pub(crate) fn increment_v_after_ppudata(
        &mut self,
    ) {
        // This changes the PPU's future VRAM fetch address, not the current
        // raster position. The next output pixel still follows the current
        // dot from left to right; the PPU does not recompute a tile from
        // screen_x / 8 for every pixel. Pattern data is already flowing
        // through internal shift registers, while v selects the tile and
        // fine-Y data fetched for upcoming pixels. Therefore a $2007 access
        // can change which tile is fetched later without moving the current
        // dot or redrawing the pixel that is already being output.
        if self.ppudata_access_during_rendering() {
            self.increment_coarse_x();
            self.increment_y();
        } else {
            let increment =
                self.vram_address_increment();

            self.v = self
                .v
                .wrapping_add(increment)
                & INTERNAL_VRAM_ADDRESS_MASK;
        }
    }

    pub fn temporary_vram_address(
        &self,
    ) -> u16 {
        self.t
    }

    pub fn fine_x_scroll(
        &self,
    ) -> u8 {
        self.x
    }

    pub fn write_toggle_is_second(
        &self,
    ) -> bool {
        self.w
    }

    pub fn temporary_coarse_x(
        &self,
    ) -> u8 {
        (self.t & COARSE_X_MASK)
            as u8
    }

    pub fn temporary_coarse_y(
        &self,
    ) -> u8 {
        ((self.t & COARSE_Y_MASK) >> 5)
            as u8
    }

    pub fn temporary_nametable(
        &self,
    ) -> u8 {
        ((self.t & NAMETABLE_MASK) >> 10)
            as u8
    }

    pub fn temporary_fine_y(
        &self,
    ) -> u8 {
        ((self.t & FINE_Y_MASK) >> 12)
            as u8
    }

    pub fn nmi_enabled(&self) -> bool {
        self.ctrl & CTRL_NMI_ENABLE != 0
    }

    pub fn background_rendering_enabled(&self) -> bool {
        self.mask & MASK_SHOW_BACKGROUND != 0
    }

    pub fn sprite_rendering_enabled(&self) -> bool {
        self.mask & MASK_SHOW_SPRITES != 0
    }

    pub fn rendering_enabled(&self) -> bool {
        self.background_rendering_enabled() || self.sprite_rendering_enabled()
    }

    fn should_skip_odd_frame_dot(&self) -> bool {
        self.is_odd_frame()
            && self.rendering_enabled() 
            && self.scanline == NTSC_PRE_RENDER_SCANLINE
            && self.dot == NTSC_ODD_FRAME_SKIP_DOT
    }

    fn ppudata_access_during_rendering(
        &self,
    ) -> bool {
        self.rendering_enabled()
            && (
                self.is_visible_scanline()
                || self.is_pre_render_scanline()
            )
    }

    fn increment_coarse_x(
        &mut self,
    ) {
        if self.v
            & COARSE_X_MASK
            == COARSE_X_MASK
        {
            // coarse X 31 → 0
            self.v &=
                !COARSE_X_MASK;

            // Toggle horizontal nametable bit.
            self.v ^=
                0x0400;
        } else {
            self.v += 1;
        }

        self.v &=
            INTERNAL_VRAM_ADDRESS_MASK;
    }

    // During rendering, the horizontal bits of t are copied back to v at
    // dot 257. On the pre-render scanline, the vertical bits are copied from
    // t to v during dots 280-304.
    fn copy_horizontal_scroll_t_to_v(
        &mut self,
    ) {
        self.v =
            (self.v
                & !HORIZONTAL_SCROLL_BITS_MASK)
            | (self.t
                & HORIZONTAL_SCROLL_BITS_MASK);
    }

    fn copy_vertical_scroll_t_to_v(
        &mut self,
    ) {
        self.v =
            (self.v
                & !VERTICAL_SCROLL_BITS_MASK)
            | (self.t
                & VERTICAL_SCROLL_BITS_MASK);
    }

    fn step_render_scroll_address(
        &mut self,
    ) {
        if !self.rendering_enabled() {
            return;
        }

        if !(
            self.is_visible_scanline()
                || self.is_pre_render_scanline()
        ) {
            return;
        }

        // End of visible tile fetches.
        if self.dot == 256 {
            self.increment_y();
        }

        // Beginning of HBlank.
        if self.dot == 257 {
            self.copy_horizontal_scroll_t_to_v();
        }

        // Pre-render vertical reload.
        if self.is_pre_render_scanline()
            && (280..=304).contains(&self.dot)
        {
            self.copy_vertical_scroll_t_to_v();
        }
    }

    fn increment_y(
        &mut self,
    ) {
        // fine Y < 7
        if self.v
            & FINE_Y_MASK
            != FINE_Y_MASK
        {
            self.v +=
                0x1000;

            self.v &=
                INTERNAL_VRAM_ADDRESS_MASK;

            return;
        }

        // fine Y 7 → 0.
        self.v &=
            !FINE_Y_MASK;

        let mut coarse_y =
            (self.v & COARSE_Y_MASK)
            >> 5;

        match coarse_y {
            29 => {
                coarse_y = 0;

                // Toggle vertical nametable.
                self.v ^=
                    0x0800;
            }

            31 => {
                // 31 wraps without toggling NT.
                coarse_y = 0;
            }

            _ => {
                coarse_y += 1;
            }
        }

        self.v =
            (self.v & !COARSE_Y_MASK)
            | (coarse_y << 5);

        self.v &=
            INTERNAL_VRAM_ADDRESS_MASK;
    }

    fn write_scroll_first(
        &mut self,
        value: u8,
    ) {
        let coarse_x =
            u16::from(value >> 3);

        self.t =
            (self.t & !COARSE_X_MASK)
            | coarse_x;

        self.x =
            value & FINE_X_MASK;

        self.w = true;
    }

    fn write_scroll_second(
        &mut self,
        value: u8,
    ) {
        let coarse_y =
            u16::from(value >> 3)
                << 5;

        let fine_y =
            u16::from(
                value & FINE_Y_VALUE_MASK,
            ) << 12;

        self.t =
            (self.t
                & !(COARSE_Y_MASK
                    | FINE_Y_MASK))
            | coarse_y
            | fine_y;

        self.t &=
            INTERNAL_VRAM_ADDRESS_MASK;

        self.w = false;
    }

    pub fn write_scroll(
        &mut self,
        value: u8,
    ) {
        if !self.w {
            self.write_scroll_first(
                value,
            );
        } else {
            self.write_scroll_second(
                value,
            );
        }
    }

    pub fn write_addr(
        &mut self,
        value: u8,
    ) {
        if !self.w {
            self.write_addr_first(
                value,
            );
        } else {
            self.write_addr_second(
                value,
            );
        }
    }

    fn write_addr_first(
        &mut self,
        value: u8,
    ) {
        let high =
            u16::from(
                value
                    & PPUADDR_HIGH_DATA_MASK,
            ) << 8;

        self.t =
            (self.t
                & INTERNAL_LOW_BYTE_MASK)
            | high;

        self.w = true;
    }

    fn write_addr_second(
        &mut self,
        value: u8,
    ) {
        self.t =
            (self.t
                & INTERNAL_HIGH_7_BITS_MASK)
            | u16::from(value);

        self.v =
            self.t;

        self.w = false;
    }

    pub fn write_mask(&mut self, value: u8) {
        // TODO: NESdev documents that changing PPUMASK does not always take
        // effect ideally and instantly throughout the PPU. Toggling rendering
        // mid-screen has a delay of roughly a few dots and can cause other
        // side effects. Enabling rendering too late on the pre-render
        // scanline can even prevent the odd-frame dot skip.
        self.mask = value;
    }

    pub fn nmi_line_asserted(&self) -> bool {
        self.nmi_line_asserted
    }

    fn nmi_condition(&self) -> bool {
        self.vblank_flag() && self.nmi_enabled()
    }

    fn update_nmi_line(&mut self) -> bool {
        let was_asserted = self.nmi_line_asserted;

        let is_asserted = self.nmi_condition();

        self.nmi_line_asserted = is_asserted;

        !was_asserted && is_asserted
    }

    // Writing PPUCTRL can trigger an NMI edge immediately, without waiting
    // for another PPU tick, if VBlank is already active and bit 7 changes
    // from 0 to 1. NMI output is effectively VBlank flag AND NMI enable.
    // TODO: Real hardware has initial power/reset behavior that can suppress
    // early PPUCTRL writes. We do not model power-up timing yet, so write_ctrl
    // accepts writes deterministically for now.
    pub fn write_ctrl(&mut self, value: u8) -> PpuEvents {
        self.ctrl = value;
        self.update_t_nametable_bits(value);

        let mut events = PpuEvents::default();

        events.nmi_edge = self.update_nmi_line();


        events
    }

    pub fn vblank_flag(&self) -> bool {
        self.status & STATUS_VBLANK != 0
    }

    pub fn sprite_overflow_flag(
        &self,
    ) -> bool {
        self.status
            & STATUS_SPRITE_OVERFLOW
            != 0
    }

    pub fn sprite_zero_hit_flag(
        &self,
    ) -> bool {
        self.status
            & STATUS_SPRITE_ZERO_HIT
            != 0
    }

    pub fn read_status(&mut self) -> u8 {
        // Reading PPUSTATUS returns the old VBlank state in bit 7,
        // then clears the internal VBlank flag.
        // Remaining in the VBlank scanline region does not set the flag
        // again. It is set again only by the next frame's exact VBlank-start
        // event at scanline 241, dot 1.
        // Reading $2002 also resets the internal write toggle `w`, which is
        // shared by the two-write PPUSCROLL ($2005) and PPUADDR ($2006) ports.
        // TODO: Model the hardware quirk where reading PPUSTATUS very close
        // to the start of VBlank can suppress the VBlank flag and NMI for
        // that frame. For example, a read coinciding with the dot before the
        // VBlank-set event can cause software to miss VBlank.
        // TODO: A PPUSTATUS read racing with scanline 241, dot 1 can suppress
        // both VBlank and NMI. We do not yet interleave CPU bus accesses at
        // individual PPU-dot granularity, so modeling this race now would
        // create false precision. See:
        // https://nesdev.org/wiki/PPU_programmer_reference
        let value = self.status;

        // Read $2002 resets the shared
        // PPUSCROLL/PPUADDR write toggle.
        self.w = false;

        self.set_vblank_flag(false);

        let _ = self.update_nmi_line();

        value
    }

    fn set_flag(
        &mut self,
        flag: u8,
        value: bool,
    ) {
        if value {
            self.status |= flag;
        } else {
            self.status &= !flag;
        }
    }

    fn set_sprite_overflow_flag(
        &mut self,
        value: bool,
    ) {
        self.set_flag(
            STATUS_SPRITE_OVERFLOW,
            value,
        );
    }

    fn set_sprite_zero_hit_flag(
        &mut self,
        value: bool,
    ) {
        if value {
            self.status |=
                STATUS_SPRITE_ZERO_HIT;
        } else {
            self.status &=
                !STATUS_SPRITE_ZERO_HIT;
        }
    }

    fn set_vblank_flag(&mut self, value: bool) {
        if value {
            self.status |= STATUS_VBLANK;
        } else {
            self.status &= !STATUS_VBLANK;
        }
    }

    fn is_vblank_start_position(&self) -> bool {
        self.scanline == NTSC_VBLANK_START_SCANLINE && self.dot == VBLANK_EVENT_DOT
    }

    fn is_vblank_end_position(&self) -> bool {
        self.scanline == NTSC_PRE_RENDER_SCANLINE && self.dot == VBLANK_EVENT_DOT
    }

    pub fn tick(&mut self) -> PpuEvents {
        self.tick_with_memory(|_| 0)
    }

    pub fn tick_with_memory<F>(
        &mut self,
        mut ppu_read: F,
    ) -> PpuEvents
    where
        F: FnMut(u16) -> u8,
    {
        let mut events = PpuEvents::default();

        // Event process in the current position
        // BEFORE moving to the next dot.
        if self.is_vblank_start_position() {
            self.set_vblank_flag(true);

            events.vblank_started = true;

            events.nmi_edge = self.update_nmi_line();
        }

        if self.is_vblank_end_position() {
            self.set_vblank_flag(false);

            self.set_sprite_overflow_flag(
                false,
            );

            self.set_sprite_zero_hit_flag(
                false,
            );

            events.vblank_ended = true;

            let _ = self.update_nmi_line();
        }

        self.step_background_output();
        self.step_sprite_output();
        self.step_pixel_compositor();
        self.step_framebuffer(
            &mut ppu_read,
            &mut events,
        );
        self.step_background_pipeline(
            &mut ppu_read,
        );
        self.step_sprite_pipeline();
        self.step_sprite_fetch(
            &mut ppu_read,
        );
        self.advance_position();

        events
    }

    pub fn ticks(&mut self, ticks: u64) {
        for _ in 0..ticks {
            let _ = self.tick();
        }
    }

    fn ticks_until_next_frame(
        ppu: &mut Ppu,
    ) -> u64 {
        let starting_frame =
            ppu.frame();

        let mut ticks =
            0u64;

        while ppu.frame()
            == starting_frame
        {
            let _ =
                ppu.tick();

            ticks += 1;
        }

        ticks
    }

    fn advance_position(&mut self) {
        if self.should_skip_odd_frame_dot() {
            self.dot = 0;
            self.scanline = 0;
            self.frame += 1;

            return;
        }

        self.dot += 1;

        if self.dot == NTSC_DOTS_PER_SCANLINE {
            self.dot = 0;
            self.scanline += 1;

            if self.scanline == NTSC_SCANLINES_PER_FRAME {
                self.scanline = 0;
                self.frame += 1;
            }
        }
    }

    pub fn is_odd_frame(&self) -> bool {
        self.frame % 2 == 1
    }

    pub fn is_visible_scanline(&self) -> bool {
        self.scanline >= NTSC_FIRST_VISIBLE_SCANLINE && self.scanline <= NTSC_LAST_VISIBLE_SCANLINE
    }

    // For our logical framebuffer, visible dots map directly to screen X:
    // dot 1 -> x=0, ..., dot 256 -> x=255. This is a convenient common
    // emulator model. The physical 2C02 has internal pipeline delays: NESdev
    // notes that sprite-zero-hit circuitry behaves as though the picture
    // starts at cycle 2, while the physical pixel output is delayed further.
    // https://www.nesdev.org/wiki/PPU_rendering
    fn visible_screen_x(
        &self,
    ) -> Option<u16> {
        if !self.is_visible_scanline()
            || !(1..=256).contains(&self.dot)
        {
            return None;
        }

        Some(self.dot - 1)
    }

    fn visible_screen_y(
        &self,
    ) -> Option<u16> {
        if !self.is_visible_scanline() {
            return None;
        }

        Some(self.scanline)
    }

    pub fn is_post_render_scanline(&self) -> bool {
        self.scanline == NTSC_POST_RENDER_SCANLINE
    }

    pub fn is_vblank_scanline_region(&self) -> bool {
        self.scanline >= NTSC_VBLANK_START_SCANLINE && self.scanline <= NTSC_VBLANK_END_SCANLINE
    }

    pub fn is_pre_render_scanline(&self) -> bool {
        self.scanline == NTSC_PRE_RENDER_SCANLINE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_y_advances_fine_y_before_coarse_y() {
        let mut ppu = Ppu::new();

        ppu.v = (3 << 12) | (5 << 5);

        ppu.increment_y();

        assert_eq!(
            (ppu.v & FINE_Y_MASK) >> 12,
            4
        );

        assert_eq!(
            (ppu.v & COARSE_Y_MASK) >> 5,
            5
        );
    }

    #[test]
    fn increment_y_wraps_coarse_y_29_and_toggles_vertical_nametable() {
        let mut ppu = Ppu::new();

        ppu.v = (7 << 12) | (29 << 5);

        ppu.increment_y();

        assert_eq!(
            (ppu.v & FINE_Y_MASK) >> 12,
            0
        );

        assert_eq!(
            (ppu.v & COARSE_Y_MASK) >> 5,
            0
        );

        assert_ne!(ppu.v & 0x0800, 0);
    }

    #[test]
    fn increment_coarse_x_advances_and_wraps_with_horizontal_nametable_toggle() {
        let mut ppu = Ppu::new();

        ppu.v = 12;
        ppu.increment_coarse_x();

        assert_eq!(ppu.v & COARSE_X_MASK, 13);

        ppu.v = 31;
        ppu.increment_coarse_x();

        assert_eq!(ppu.v & COARSE_X_MASK, 0);
        assert_ne!(ppu.v & 0x0400, 0);
    }

    #[test]
    fn ppudata_address_masks_to_14_bits_and_selects_vram_increment() {
        let mut ppu = Ppu::new();

        ppu.v = 0x7FFF;

        assert_eq!(ppu.ppudata_address(), 0x3FFF);
        assert_eq!(ppu.data_read_buffer(), 0);
        assert_eq!(ppu.vram_address_increment(), 1);

        ppu.write_ctrl(CTRL_VRAM_INCREMENT);

        assert_eq!(ppu.vram_address_increment(), 32);
    }

    #[test]
    fn test_ppu_starts_at_scanline_zero_dot_zero() {
        let ppu = Ppu::new();

        assert_eq!(ppu.dot(), 0);
        assert_eq!(ppu.scanline(), 0);
        assert_eq!(ppu.frame(), 0);
    }

    #[test]
    fn ppu_default_starts_at_the_same_state_as_new() {
        let from_default = Ppu::default();
        let from_new = Ppu::new();

        assert_eq!(from_default, from_new);
    }

    #[test]
    fn test_ppu_tick_advances_one_dot() {
        let mut ppu = Ppu::new();

        ppu.tick();

        assert_eq!(ppu.dot(), 1);
        assert_eq!(ppu.scanline(), 0);
        assert_eq!(ppu.frame(), 0);
    }

    #[test]
    fn dot_340_still_on_same_scanline() {
        let mut ppu = Ppu::new();

        for _ in 0..NTSC_DOTS_PER_SCANLINE - 1 {
            ppu.tick();
        }

        assert_eq!(ppu.dot(), NTSC_DOTS_PER_SCANLINE - 1);
        assert_eq!(ppu.scanline(), 0);
        assert_eq!(ppu.frame(), 0);
    }

    #[test]
    fn dot_341_advances_to_next_scanline() {
        let mut ppu = Ppu::new();

        for _ in 0..NTSC_DOTS_PER_SCANLINE {
            ppu.tick();
        }

        assert_eq!(ppu.dot(), 0);
        assert_eq!(ppu.scanline(), 1);
        assert_eq!(ppu.frame(), 0);
    }

    #[test]
    fn test_ppu_ticks_advances_multiple_dots() {
        let mut ppu = Ppu::new();
        ppu.ticks(u64::from(NTSC_DOTS_PER_SCANLINE));

        assert_eq!(ppu.dot(), 0);
        assert_eq!(ppu.scanline(), 1);
        assert_eq!(ppu.frame(), 0);
    }

    #[test]
    fn after_visible_scanlines_ppu_enters_post_render() {
        let mut ppu = Ppu::new();

        let ticks = u64::from(NTSC_DOTS_PER_SCANLINE) * 240;

        // Scanlines 0..=239 are the 240 visible scanlines.
        // After 240 complete scanlines, the PPU is at scanline 240,
        // which is the post-render scanline. VBlank starts later,
        // at scanline 241.
        ppu.ticks(ticks);

        assert_eq!(ppu.scanline(), NTSC_POST_RENDER_SCANLINE);

        assert_eq!(ppu.dot(), 0);
    }

    #[test]
    fn after_post_render_ppu_enters_vblank() {
        let mut ppu = Ppu::new();

        let ticks = u64::from(NTSC_DOTS_PER_SCANLINE) * u64::from(NTSC_VBLANK_START_SCANLINE);

        ppu.ticks(ticks);

        assert_eq!(ppu.scanline(), NTSC_VBLANK_START_SCANLINE);

        assert_eq!(ppu.dot(), 0);
    }

    #[test]
    fn total_ticks_per_frame_without_odd_frame_skip_is_89342() {
        let mut ppu = Ppu::new();

        let ticks = u64::from(NTSC_DOTS_PER_SCANLINE) * u64::from(NTSC_SCANLINES_PER_FRAME);

        assert_eq!(ticks, 89_342);

        ppu.ticks(ticks);

        assert_eq!(ppu.dot(), 0);
        assert_eq!(ppu.scanline(), 0);
        assert_eq!(ppu.frame(), 1);
    }

    #[test]
    fn parity_frame_can_be_determined() {
        let mut ppu = Ppu::new();

        assert_eq!(ppu.is_odd_frame(), false);

        let ticks = u64::from(NTSC_DOTS_PER_SCANLINE) * u64::from(NTSC_SCANLINES_PER_FRAME);

        ppu.ticks(ticks);

        assert_eq!(ppu.is_odd_frame(), true);
    }

    #[test]
    fn even_frame_has_89342_ticks_without_odd_frame_skip() {
        let mut ppu = Ppu::new();

        assert_eq!(ppu.frame(), 0);
        assert!(!ppu.is_odd_frame());

        let ticks = Ppu::ticks_until_next_frame(&mut ppu);

        assert_eq!(ticks, 89_342);
        assert_eq!(ppu.frame(), 1);
        assert_eq!(ppu.scanline(), 0);
        assert_eq!(ppu.dot(), 0);
    }

    #[test]
    fn odd_rendered_frame_has_89341_ticks_with_dot_340_skipped() {
        let mut ppu = Ppu::new();

        // Move to an odd frame, then enable rendering so the pre-render
        // scanline performs the odd-frame dot skip.
        ppu.ticks(89_342);
        ppu.write_mask(MASK_SHOW_BACKGROUND);

        assert_eq!(ppu.frame(), 1);
        assert!(ppu.is_odd_frame());

        let ticks = Ppu::ticks_until_next_frame(&mut ppu);

        assert_eq!(ticks, 89_341);
        assert_eq!(ppu.frame(), 2);
        assert_eq!(ppu.scanline(), 0);
        assert_eq!(ppu.dot(), 0);
    }

    #[test]
    fn odd_frame_skips_dot_340_when_rendering_is_enabled() {
        let mut ppu = Ppu::new();

        ppu.frame = 1;
        ppu.scanline = NTSC_PRE_RENDER_SCANLINE;
        ppu.dot = NTSC_ODD_FRAME_SKIP_DOT;
        ppu.write_mask(MASK_SHOW_BACKGROUND);

        ppu.tick();

        assert_eq!(ppu.frame(), 2);
        assert_eq!(ppu.scanline(), NTSC_FIRST_VISIBLE_SCANLINE);
        assert_eq!(ppu.dot(), 0);
    }

    #[test]
    fn odd_frame_does_not_skip_dot_340_when_rendering_is_disabled() {
        let mut ppu = Ppu::new();

        ppu.frame = 1;
        ppu.scanline = NTSC_PRE_RENDER_SCANLINE;
        ppu.dot = NTSC_ODD_FRAME_SKIP_DOT;
        ppu.write_mask(!(MASK_SHOW_BACKGROUND | MASK_SHOW_SPRITES));

        ppu.tick();

        assert_eq!(ppu.frame(), 1);
        assert_eq!(ppu.scanline(), NTSC_PRE_RENDER_SCANLINE);
        assert_eq!(ppu.dot(), NTSC_ODD_FRAME_SKIP_DOT + 1);

    }

    #[test]
    fn even_frame_does_not_skip_dot_340() {
        let mut ppu = Ppu::new();

        ppu.frame = 0;
        ppu.scanline = NTSC_PRE_RENDER_SCANLINE;
        ppu.dot = NTSC_ODD_FRAME_SKIP_DOT;
        ppu.write_mask(MASK_SHOW_BACKGROUND);

        ppu.tick();

        assert_eq!(ppu.frame(), 0);
        assert_eq!(ppu.scanline(), NTSC_PRE_RENDER_SCANLINE);
        assert_eq!(ppu.dot(), NTSC_ODD_FRAME_SKIP_DOT + 1);
    }

    #[test]
    fn scanline_region_helpers_match_ntsc_regions() {
        let mut ppu = Ppu::new();

        assert!(ppu.is_visible_scanline());
        assert!(!ppu.is_post_render_scanline());
        assert!(!ppu.is_vblank_scanline_region());
        assert!(!ppu.is_pre_render_scanline());

        ppu.ticks(u64::from(NTSC_DOTS_PER_SCANLINE) * 240);

        assert!(!ppu.is_visible_scanline());
        assert!(ppu.is_post_render_scanline());
        assert!(!ppu.is_vblank_scanline_region());
        assert!(!ppu.is_pre_render_scanline());

        ppu.ticks(u64::from(NTSC_DOTS_PER_SCANLINE));

        assert!(!ppu.is_visible_scanline());
        assert!(!ppu.is_post_render_scanline());
        assert!(ppu.is_vblank_scanline_region());
        assert!(!ppu.is_pre_render_scanline());

        ppu.ticks(
            u64::from(NTSC_DOTS_PER_SCANLINE)
                * u64::from(NTSC_PRE_RENDER_SCANLINE - NTSC_VBLANK_START_SCANLINE),
        );

        assert!(!ppu.is_visible_scanline());
        assert!(!ppu.is_post_render_scanline());
        assert!(!ppu.is_vblank_scanline_region());
        assert!(ppu.is_pre_render_scanline());
    }

    #[test]
    fn set_vblank_flag_only_changes_vblank_bit() {
        let mut ppu = Ppu::new();

        ppu.status = 0b0110_0000;

        ppu.set_vblank_flag(true);

        assert_eq!(ppu.status(), 0b1110_0000);

        ppu.set_vblank_flag(false);

        assert_eq!(ppu.status(), 0b0110_0000);
    }

    #[test]
    fn read_status_returns_old_status_then_clears_vblank_flag() {
        let mut ppu = Ppu::new();

        ppu.status = 0b0110_0000 | STATUS_VBLANK;

        let value = ppu.read_status();

        assert_eq!(value, 0b1110_0000);

        assert!(!ppu.vblank_flag());
        assert_eq!(ppu.status(), 0b0110_0000);

        // A second read sees the already-cleared VBlank flag.
        assert_eq!(ppu.read_status(), 0b0110_0000);
    }

    #[test]
    fn read_status_resets_scroll_write_toggle_for_next_first_write() {
        let mut ppu = Ppu::new();

        assert!(!ppu.write_toggle_is_second());

        // The first PPUSCROLL write changes w to the second-write state.
        ppu.write_scroll(0x25);
        assert!(ppu.write_toggle_is_second());

        // Reading PPUSTATUS resets w, so the next PPUSCROLL write is first.
        let _ = ppu.read_status();
        assert!(!ppu.write_toggle_is_second());

        ppu.write_scroll(0x12);
        assert!(ppu.write_toggle_is_second());
    }

    #[test]
    fn nmi_condition_requires_vblank_and_nmi_enable() {
        let mut ppu = Ppu::new();

        assert_eq!(ppu.ctrl(), 0);
        assert!(!ppu.nmi_enabled());
        assert!(!ppu.nmi_condition());

        ppu.set_vblank_flag(true);
        assert!(!ppu.nmi_condition());

        let events = ppu.write_ctrl(CTRL_NMI_ENABLE);

        assert_eq!(ppu.ctrl(), CTRL_NMI_ENABLE);
        assert!(ppu.nmi_enabled());
        assert!(ppu.nmi_condition());
        assert!(events.nmi_edge());
    }

    #[test]
    fn nmi_line_reports_only_false_to_true_edges() {
        let mut ppu = Ppu::new();

        ppu.set_vblank_flag(true);

        assert!(!ppu.nmi_line_asserted());
        let events = ppu.write_ctrl(CTRL_NMI_ENABLE);

        assert!(events.nmi_edge());
        assert!(ppu.nmi_line_asserted());

        // The line remains asserted, so no second edge is reported.
        assert!(!ppu.update_nmi_line());

        ppu.set_vblank_flag(false);
        assert!(!ppu.update_nmi_line());
        assert!(!ppu.nmi_line_asserted());

        // A later false-to-true transition produces a new edge.
        ppu.set_vblank_flag(true);
        let events = ppu.write_ctrl(CTRL_NMI_ENABLE);

        assert!(events.nmi_edge());
    }

    #[test]
    fn ppu_events_default_all_disabled() {
        let result = PpuEvents::default();

        assert!(!result.vblank_started());

        assert!(!result.vblank_ended());

        assert!(!result.nmi_edge());
    }

    #[test]
    fn vblank_position_helpers_match_start_and_end_positions() {
        let mut ppu = Ppu::new();

        assert!(!ppu.is_vblank_start_position());
        assert!(!ppu.is_vblank_end_position());

        // Before dot 1 of the VBlank-start scanline, neither event matches.
        ppu.ticks(u64::from(NTSC_DOTS_PER_SCANLINE) * u64::from(NTSC_VBLANK_START_SCANLINE));

        assert_eq!(ppu.scanline(), NTSC_VBLANK_START_SCANLINE);
        assert_eq!(ppu.dot(), 0);
        assert!(!ppu.is_vblank_start_position());
        assert!(!ppu.is_vblank_end_position());

        // The next position is scanline 241, dot 1: VBlank starts here.
        ppu.tick();

        assert_eq!(ppu.scanline(), NTSC_VBLANK_START_SCANLINE);
        assert_eq!(ppu.dot(), VBLANK_EVENT_DOT);
        assert!(ppu.is_vblank_start_position());
        assert!(!ppu.is_vblank_end_position());

        // Move to pre-render scanline 261, dot 1.
        ppu.ticks(
            u64::from(NTSC_DOTS_PER_SCANLINE)
                * u64::from(NTSC_PRE_RENDER_SCANLINE - NTSC_VBLANK_START_SCANLINE),
        );

        assert_eq!(ppu.scanline(), NTSC_PRE_RENDER_SCANLINE);
        assert_eq!(ppu.dot(), VBLANK_EVENT_DOT);
        assert!(!ppu.is_vblank_start_position());
        assert!(ppu.is_vblank_end_position());
    }

    #[test]
    fn tick_reports_vblank_start_and_end_events() {
        let mut ppu = Ppu::new();

        // Position the PPU at scanline 241, dot 1.
        ppu.ticks(
            u64::from(NTSC_DOTS_PER_SCANLINE) * u64::from(NTSC_VBLANK_START_SCANLINE)
                + u64::from(VBLANK_EVENT_DOT),
        );

        let start_result = ppu.tick();

        assert_eq!(ppu.scanline(), NTSC_VBLANK_START_SCANLINE);
        assert_eq!(ppu.dot(), 2);
        assert!(start_result.vblank_started());
        assert!(!start_result.vblank_ended());
        assert!(ppu.vblank_flag());

        // Move from scanline 241, dot 2 to scanline 261, dot 1.
        ppu.ticks(
            u64::from(NTSC_DOTS_PER_SCANLINE)
                * u64::from(NTSC_PRE_RENDER_SCANLINE - NTSC_VBLANK_START_SCANLINE)
                - 1,
        );

        let end_result = ppu.tick();

        assert_eq!(ppu.scanline(), NTSC_PRE_RENDER_SCANLINE);
        assert_eq!(ppu.dot(), 2);
        assert!(!end_result.vblank_started());
        assert!(end_result.vblank_ended());
        assert!(!ppu.vblank_flag());
    }

    #[test]
    fn only_background_can_activate_rendering() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_BACKGROUND);

        assert!(ppu.background_rendering_enabled());

        assert!(!ppu.sprite_rendering_enabled());

        assert!(ppu.rendering_enabled());
    }

    #[test]
    fn only_sprites_can_activate_rendering() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_SPRITES);

        assert!(!ppu.background_rendering_enabled());

        assert!(ppu.sprite_rendering_enabled());

        assert!(ppu.rendering_enabled());
    }

    #[test]
    fn background_and_sprites_can_activate_rendering() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_BACKGROUND | MASK_SHOW_SPRITES);

        assert!(ppu.background_rendering_enabled());

        assert!(ppu.sprite_rendering_enabled());

        assert!(ppu.rendering_enabled());
    }

    #[test]
    fn only_background_and_sprites_can_activate_rendering() {
        let mut ppu = Ppu::new();

        ppu.write_mask(!(MASK_SHOW_BACKGROUND | MASK_SHOW_SPRITES));

        assert!(!ppu.background_rendering_enabled());

        assert!(!ppu.sprite_rendering_enabled());

        assert!(!ppu.rendering_enabled());
    }

    #[test]
    fn ppuctrl_nametable_00_writes_t_bits_10_11() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(0x00);

        assert_eq!(
            ppu.temporary_vram_address()
                & NAMETABLE_MASK,
            0x0000
        );
    }

    #[test]
    fn ppuctrl_nametable_01_writes_t_bits_10_11() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(0x01);

        assert_eq!(
            ppu.temporary_vram_address()
                & NAMETABLE_MASK,
            0x0400
        );
    }

    #[test]
    fn ppuctrl_nametable_02_writes_t_bits_10_11() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(0x02);

        assert_eq!(
            ppu.temporary_vram_address()
                & NAMETABLE_MASK,
            0x0800
        );
    }

    #[test]
    fn ppuctrl_nametable_03_writes_t_bits_10_11() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(0x03);

        assert_eq!(
            ppu.temporary_vram_address()
                & NAMETABLE_MASK,
            0x0C00
        );
    }

    #[test]
    fn temporary_address_can_parse_to_scroll_components() {
        let mut ppu =
            Ppu::new();

        // fine Y = 5
        // nametable = 2
        // coarse Y = 17
        // coarse X = 23
        ppu.t =
            (5 << 12)
            | (2 << 10)
            | (17 << 5)
            | 23;

        assert_eq!(
            ppu.temporary_fine_y(),
            5
        );

        assert_eq!(
            ppu.temporary_nametable(),
            2
        );

        assert_eq!(
            ppu.temporary_coarse_y(),
            17
        );

        assert_eq!(
            ppu.temporary_coarse_x(),
            23
        );
    }

    #[test]
    fn ppuscroll_first_write_split_coarse_and_fine_x() {
        let mut ppu =
            Ppu::new();

        ppu.write_scroll_first(
            0x25,
        );

        assert_eq!(
            ppu.temporary_coarse_x(),
            4
        );

        assert_eq!(
            ppu.fine_x_scroll(),
            5
        );

        assert!(
            ppu.write_toggle_is_second()
        );
    }

    #[test]
    fn ppuscroll_first_write_0x00_split_coarse_and_fine_x() {
        let mut ppu =
            Ppu::new();

        ppu.write_scroll_first(
            0x00,
        );

        assert_eq!(
            ppu.temporary_coarse_x(),
            0
        );

        assert_eq!(
            ppu.fine_x_scroll(),
            0
        );

        assert!(
            ppu.write_toggle_is_second()
        );
    }

    #[test]
    fn ppuscroll_second_write_split_coarse_and_fine_y() {
        let mut ppu =
            Ppu::new();

        // Test second write.
        ppu.w = true;

        ppu.write_scroll_second(
            0xA6,
        );

        assert_eq!(
            ppu.temporary_coarse_y(),
            20
        );

        assert_eq!(
            ppu.temporary_fine_y(),
            6
        );

        assert!(
            !ppu.write_toggle_is_second()
        );
    }

    #[test]
    fn ppuaddr_first_write_stores_masked_high_bits_and_preserves_low_byte() {
        let mut ppu =
            Ppu::new();

        ppu.t = 0x00A5;

        // Only the low six bits of the first PPUADDR write are used.
        ppu.write_addr_first(0xFF);

        assert_eq!(ppu.t, 0x3FA5);
        assert!(ppu.write_toggle_is_second());
    }

    #[test]
    fn ppuaddr_second_write_sets_low_byte_copies_t_to_v_and_resets_toggle() {
        let mut ppu =
            Ppu::new();

        ppu.write_addr_first(0x21);
        assert!(ppu.write_toggle_is_second());

        ppu.write_addr_second(0xC0);

        assert_eq!(ppu.t, 0x21C0);
        assert_eq!(ppu.current_vram_address(), 0x21C0);
        assert!(!ppu.write_toggle_is_second());
    }

    #[test]
    fn ppuaddr_public_write_dispatches_first_and_second_writes() {
        let mut ppu =
            Ppu::new();

        ppu.write_addr(0x21);

        assert_eq!(ppu.temporary_vram_address(), 0x2100);
        assert!(ppu.write_toggle_is_second());

        ppu.write_addr(0xC0);

        assert_eq!(ppu.temporary_vram_address(), 0x21C0);
        assert_eq!(ppu.current_vram_address(), 0x21C0);
        assert!(!ppu.write_toggle_is_second());
    }

    #[test]
    fn ppuctrl_not_reset_w() {
        let mut ppu =
            Ppu::new();

        ppu.write_addr(
            0x20,
        );

        assert!(
            ppu.w
        );

        ppu.write_ctrl(
            0x03,
        );

        assert!(
            ppu.w
        );

        ppu.write_addr(
            0x00,
        );

        assert!(
            !ppu.w
        );

        assert_eq!(
            ppu.v,
            ppu.t
        );

        assert_eq!(
            ppu.v,
            0x2C00
        );
    }

    #[test]
    fn write_oam_addr_changes_oam_pointer() {
        let mut ppu = Ppu::new();

        ppu.write_oam_addr(
            0x80,
        );

        assert_eq!(ppu.oam_addr(), 0x80);
    }

    #[test]
    fn read_oam_data_reads_byte_in_oam_addr() {
        let mut ppu = Ppu::new();

        ppu.oam[0x80] = 0x21;

        ppu.write_oam_addr(
            0x80,
        );

        assert_eq!(ppu.read_oam_data(), 0x21);

    }

    #[test]
    fn write_oam_data_increment_oam_addr() {
        let mut ppu = Ppu::new();

        ppu.oam[0x50] = 0x21;
        ppu.oam[0x51] = 0x48;

        ppu.write_oam_addr(
            0x50,
        );

        assert_eq!(ppu.read_oam_data(), 0x21);

        ppu.write_oam_data(0x34);

        assert_eq!(ppu.oam_addr(), 0x51);
        assert_eq!(ppu.read_oam_data(), 0x48);
        assert_eq!(ppu.oam_byte(0x50), 0x34);


    }

    #[test]
    fn every_third_sprite_bytes_are_attribute_byte() {
        assert!(Ppu::is_oam_attribute_byte(0x02));
        assert!(Ppu::is_oam_attribute_byte(0x06));
        assert!(Ppu::is_oam_attribute_byte(0x0A));
    }

    #[test]
    fn unused_attribute_bits_not_stored() {
        let mut ppu = Ppu::new();

        ppu.write_oam_addr(
            0x52,
        );

        ppu.write_oam_data(0x34);

        assert_eq!(ppu.oam_byte(0x52), 0x20);
        
    }

    #[test]
    fn copies_one_sprite_into_secondary_oam() {
        let mut ppu = Ppu::new();

        ppu.write_oam_data(0x31);
        ppu.write_oam_data(0x51);
        ppu.write_oam_data(0x45);
        ppu.write_oam_data(0x63);

        ppu.copy_sprite_to_secondary_oam(0);

        assert_eq!(ppu.secondary_oam_sprite_count(), 1);
        assert_eq!(ppu.secondary_oam_byte(0), 0x31);
        assert_eq!(ppu.secondary_oam_byte(1), 0x51);
        assert_eq!(ppu.secondary_oam_byte(2), 0x45 & 0xE3);
        assert_eq!(ppu.secondary_oam_byte(3), 0x63);
        assert!(ppu.sprite_zero_in_secondary_oam());

    }

    #[test]
    fn copies_nonzero_sprite_into_secondary_oam_without_marking_sprite_zero() {
        let mut ppu = Ppu::new();

        // Sprite 0 occupies the first four OAM bytes.
        ppu.write_oam_data(0x10);
        ppu.write_oam_data(0x20);
        ppu.write_oam_data(0x21);
        ppu.write_oam_data(0x30);

        // Sprite 1 occupies the next four OAM bytes.
        ppu.write_oam_data(0x31);
        ppu.write_oam_data(0x41);
        ppu.write_oam_data(0x45);
        ppu.write_oam_data(0x51);

        ppu.copy_sprite_to_secondary_oam(1);

        assert_eq!(ppu.secondary_oam_sprite_count(), 1);
        assert_eq!(ppu.secondary_oam_byte(0), 0x31);
        assert_eq!(ppu.secondary_oam_byte(1), 0x41);
        assert_eq!(ppu.secondary_oam_byte(2), 0x45 & 0xE3);
        assert_eq!(ppu.secondary_oam_byte(3), 0x51);
        assert!(!ppu.sprite_zero_in_secondary_oam());
    }

    #[test]
    fn evaluates_only_sprites_in_range_for_next_scanline() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_SPRITES);

        for sprite in 0..SPRITE_COUNT {
            let base =
                sprite * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] = 200;
        }

        for (sprite, tile) in [
            (2usize, 0x22u8),
            (5usize, 0x55u8),
            (10usize, 0xAAu8),
        ] {
            let base =
                sprite * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] = 10;
            ppu.oam[base + 1] = tile;
        }

        ppu.evaluate_sprites_for_next_scanline(10);

        assert_eq!(ppu.secondary_oam_sprite_count(), 3);

        // Tile byte for secondary OAM slot 0.
        assert_eq!(ppu.secondary_oam_byte(1), 0x22);

        // Tile byte for secondary OAM slot 1.
        assert_eq!(ppu.secondary_oam_byte(5), 0x55);

        // Tile byte for secondary OAM slot 2.
        assert_eq!(ppu.secondary_oam_byte(9), 0xAA);
    }

    #[test]
    fn sprite_evaluation_primary_index_combines_sprite_and_byte_indices() {
        let mut ppu = Ppu::new();

        ppu.sprite_evaluation.n = 5;
        ppu.sprite_evaluation.m = 2;

        assert_eq!(
            ppu.sprite_evaluation_primary_index(),
            5 * OAM_BYTES_PER_SPRITE + 2,
        );
    }

    #[test]
    fn sprite_fetch_slot_and_cycle_maps_all_slot_boundaries() {
        assert_eq!(
            Ppu::sprite_fetch_slot_and_cycle(
                SPRITE_FETCH_START_DOT,
            ),
            (0, 1),
        );

        assert_eq!(
            Ppu::sprite_fetch_slot_and_cycle(
                SPRITE_FETCH_START_DOT + 7,
            ),
            (0, 8),
        );

        assert_eq!(
            Ppu::sprite_fetch_slot_and_cycle(
                SPRITE_FETCH_START_DOT + 8,
            ),
            (1, 1),
        );

        assert_eq!(
            Ppu::sprite_fetch_slot_and_cycle(
                SPRITE_FETCH_END_DOT,
            ),
            (7, 8),
        );
    }

    #[test]
    fn sprite_overflow_diagonal_increments_sprite_and_byte_indices() {
        let mut ppu = Ppu::new();

        ppu.sprite_evaluation.n = 8;
        ppu.sprite_evaluation.m = 0;

        for (expected_n, expected_m) in [
            (8, 0),
            (9, 1),
            (10, 2),
            (11, 3),
            (12, 0),
            (13, 1),
            (14, 2),
            (15, 3),
        ] {
            assert_eq!(
                ppu.sprite_evaluation.n,
                expected_n,
            );

            assert_eq!(
                ppu.sprite_evaluation.m,
                expected_m,
            );

            ppu.increment_sprite_overflow_diagonal();
        }
    }

    #[test]
    fn sprite_height_follows_ppuctrl_sprite_size_bit() {
        let mut ppu = Ppu::new();

        assert_eq!(ppu.sprite_height(), 8);

        ppu.write_ctrl(CTRL_SPRITE_SIZE);

        assert_eq!(ppu.sprite_height(), 16);
    }

    #[test]
    fn sprite_evaluation_is_skipped_when_rendering_is_disabled_or_scanline_is_not_visible() {
        let mut ppu = Ppu::new();

        ppu.oam[0] = 10;
        ppu.evaluate_sprites_for_next_scanline(10);

        assert_eq!(ppu.secondary_oam_sprite_count(), 0);

        ppu.write_mask(MASK_SHOW_SPRITES);
        ppu.evaluate_sprites_for_next_scanline(
            NTSC_LAST_VISIBLE_SCANLINE + 1,
        );

        assert_eq!(ppu.secondary_oam_sprite_count(), 0);
    }

    #[test]
    fn sprite_evaluation_stops_after_eight_sprites() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_SPRITES);

        for sprite_index in 0..9usize {
            let base =
                sprite_index * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] = 10;
            ppu.oam[base + 1] = sprite_index as u8;
        }

        ppu.evaluate_sprites_for_next_scanline(10);

        assert_eq!(
            ppu.secondary_oam_sprite_count(),
            SECONDARY_OAM_SPRITE_CAPACITY as u8,
        );

        assert_eq!(ppu.secondary_oam_byte(1), 0);
        assert_eq!(ppu.secondary_oam_byte(5), 1);
        assert_eq!(ppu.secondary_oam_byte(29), 7);
    }

    #[test]
    fn copying_sprite_when_secondary_oam_is_full_does_nothing() {
        let mut ppu = Ppu::new();

        ppu.secondary_oam_sprite_count =
            SECONDARY_OAM_SPRITE_CAPACITY as u8;

        ppu.copy_sprite_to_secondary_oam(0);

        assert_eq!(
            ppu.secondary_oam_sprite_count(),
            SECONDARY_OAM_SPRITE_CAPACITY as u8,
        );
    }

    #[test]
    fn increment_y_handles_coarse_y_thirty_and_thirty_one() {
        let mut ppu = Ppu::new();

        ppu.v = FINE_Y_MASK | (30 << 5);
        ppu.increment_y();

        assert_eq!((ppu.v & COARSE_Y_MASK) >> 5, 31);

        ppu.v = FINE_Y_MASK | (31 << 5);
        ppu.increment_y();

        assert_eq!((ppu.v & COARSE_Y_MASK) >> 5, 0);
    }

    #[test]
    fn ppudata_increment_uses_rendering_path_on_pre_render_scanline() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_BACKGROUND);
        ppu.scanline = NTSC_PRE_RENDER_SCANLINE;
        ppu.v = 0;

        ppu.increment_v_after_ppudata();

        assert_eq!(ppu.v, 0x1001);
    }

    #[test]
    fn secondary_oam_clear_need_read_and_write_dot() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND,
        );

        ppu.scanline =
            10;

        ppu.dot =
            1;

        ppu.secondary_oam.fill(
            0x12,
        );

        // Process dot 1: only latch $FF.
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.dot(),
            2
        );

        assert_eq!(
            ppu.secondary_oam[0],
            0x12
        );

        assert_eq!(
            ppu.oam_data_latch,
            0xFF
        );

        // Process dot 2: actual write.
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.secondary_oam[0],
            0xFF
        );

        assert_eq!(
            ppu.dot(),
            3
        );

    }

    #[test]
    fn secondary_oam_finished_clear_after_dot_64() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND,
        );

        ppu.scanline =
            10;

        ppu.dot =
            1;

        ppu.secondary_oam.fill(
            0x00,
        );

        // Process dots 1 through 64.
        for _ in 0..64 {
            let _ =
                ppu.tick();
        }

        assert_eq!(
            ppu.dot(),
            65
        );

        for byte in
            ppu.secondary_oam
        {
            assert_eq!(
                byte,
                0xFF
            );
        }
    }

    #[test]
    fn sprite_out_of_range_need_two_dots() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            10;

        ppu.dot =
            65;

        ppu.oam[0] =
            100;

        // dot 65:
        // read sprite 0 Y.
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.dot(),
            66
        );

        assert_eq!(
            ppu.sprite_evaluation.n,
            0
        );

        assert_eq!(
            ppu.sprite_evaluation.m,
            0
        );

        assert_eq!(
            ppu.oam_data_latch,
            100
        );

        // dot 66:
        // write/test Y, discover out-of-range.
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.dot(),
            67
        );

        assert_eq!(
            ppu.sprite_evaluation.n,
            1
        );

        assert_eq!(
            ppu.sprite_evaluation.m,
            0
        );

        assert_eq!(
            ppu.secondary_oam_sprite_count(),
            0
        );

        assert_eq!(
            ppu.secondary_oam_byte(0),
            100
        );

        assert_eq!(
            ppu.sprite_evaluation
                .secondary_addr,
            0
        );
    }

    #[test]
    fn sprite_in_range_need_eight_dots() {
        // An 8x8 sprite occupies eight vertical rows. With OAM Y = 10,
        // evaluation scanlines 10 through 17 are in range; scanline 18 is
        // already outside the sprite. The upper bound is inclusive and the
        // lower bound is exclusive because the check uses row < height.
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            10;

        ppu.dot =
            65;

        ppu.oam[0] =
            10;

        ppu.oam[1] =
            0x22;

        ppu.oam[2] =
            0x80;

        ppu.oam[3] =
            50;

        for _ in 0..8 {
            let _ =
                ppu.tick();
        }

        assert_eq!(
            ppu.dot(),
            73
        );

        assert_eq!(
            ppu.secondary_oam_sprite_count(),
            1
        );

        assert_eq!(
            ppu.sprite_evaluation.n,
            1
        );

        assert_eq!(
            ppu.sprite_evaluation.m,
            0
        );

        assert_eq!(
            ppu.secondary_oam_byte(0),
            10
        );

        assert_eq!(
            ppu.secondary_oam_byte(1),
            0x22
        );

        assert_eq!(
            ppu.secondary_oam_byte(2),
            0x80
        );

        assert_eq!(
            ppu.secondary_oam_byte(3),
            50
        );

        assert_eq!(
            ppu.sprite_evaluation
                .secondary_addr,
            4
        );

    }

    #[test]
    fn evaluation_mixed_out_dan_in_range_uses_2_plus_8_dots() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            10;

        ppu.dot =
            65;

        // Sprite 0: out.
        ppu.oam[0] =
            100;

        // Sprite 1: in.
        ppu.oam[4] =
            10;

        ppu.oam[5] =
            0x55;

        ppu.oam[6] =
            0x80;

        ppu.oam[7] =
            70;

        for _ in 0..10 {
            let _ =
                ppu.tick();
        }

        assert_eq!(
            ppu.dot(),
            75
        );

        assert_eq!(
            ppu.secondary_oam_sprite_count(),
            1
        );

        // Sprite 1 overwrote sprite 0's
        // out-of-range Y candidate.
        assert_eq!(
            ppu.secondary_oam_byte(0),
            10
        );

        assert_eq!(
            ppu.secondary_oam_byte(1),
            0x55
        );

        assert_eq!(
            ppu.sprite_evaluation.n,
            2
        );
    }

    #[test]
    fn sixty_four_sprite_out_of_range_finished_in_128_dots() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            10;

        ppu.dot =
            65;

        for sprite in
            0..SPRITE_COUNT
        {
            let base =
                sprite
                    * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] =
                200;
        }

        ppu.oam[(SPRITE_COUNT - 1) * OAM_BYTES_PER_SPRITE] = 230;

        for _ in 0..128 {
            let _ =
                ppu.tick();
        }

        assert_eq!(
            ppu.dot(),
            193
        );

        assert!(
            ppu.sprite_evaluation.done
        );

        assert_eq!(
            ppu.sprite_evaluation.n,
            0
        );

        assert_eq!(
            ppu.secondary_oam_sprite_count(),
            0
        );

        // First empty secondary slot stores last Y candidate
        assert_eq!(
            ppu.secondary_oam_byte(0),
            230
        );
    }

    #[test]
    fn eight_sprite_in_range_fills_secondary_oam_in_64_dots() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            20;

        ppu.dot =
            65;

        for sprite in 0..8usize {
            let base =
                sprite
                    * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] =
                20;

            ppu.oam[base + 1] =
                sprite as u8;

            ppu.oam[base + 2] =
                0;

            ppu.oam[base + 3] =
                (sprite * 8) as u8;
        }

        for _ in 0..64 {
            let _ =
                ppu.tick();
        }

        assert_eq!(
            ppu.dot(),
            129
        );

        assert_eq!(
            ppu.secondary_oam_sprite_count(),
            8
        );

        assert_eq!(
            ppu.sprite_evaluation
                .secondary_addr,
            32
        );

        assert!(
            ppu.sprite_evaluation
                .secondary_full
        );
    }

    #[test]
    fn sprite_zero_latch_activates_when_y_sprite_zero_in_range() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            20;

        ppu.dot =
            65;

        ppu.oam[0] =
            20;

        // Read Y.
        let _ =
            ppu.tick();

        assert!(
            !ppu.sprite_zero_in_secondary_oam()
        );

        // Evaluate/write Y.
        let _ =
            ppu.tick();

        assert!(
            ppu.sprite_zero_in_secondary_oam()
        );
    }

    #[test]
    fn read_ppustatus_not_clear_sprite_overflow() {
        let mut ppu =
            Ppu::new();

        ppu.set_sprite_overflow_flag(
            true,
        );

        let status =
            ppu.read_status();

        assert_ne!(ppu.status & STATUS_SPRITE_OVERFLOW, 0);

        assert!(
            ppu.sprite_overflow_flag()
        );

    }

    #[test]
    fn pre_render_dot_one_clears_sprite_overflow() {
        let mut ppu =
            Ppu::new();

        ppu.set_sprite_overflow_flag(
            true,
        );

        assert!(
            ppu.sprite_overflow_flag()
        );

        ppu.scanline =
            NTSC_PRE_RENDER_SCANLINE;

        ppu.dot = 1;

        let _ = ppu.tick();

        assert_eq!(ppu.status & STATUS_SPRITE_OVERFLOW, 0);

        assert!(
            !ppu.sprite_overflow_flag()
        );

    }

    #[test]
    fn sprite_zero_hit_flag_reports_set_and_cleared_value() {
        let mut ppu = Ppu::new();

        ppu.set_sprite_zero_hit_flag(true);
        assert!(ppu.sprite_zero_hit_flag());

        ppu.set_sprite_zero_hit_flag(false);
        assert!(!ppu.sprite_zero_hit_flag());
    }

    #[test]
    fn should_set_sprite_zero_hit_checks_all_hardware_conditions() {
        let mut ppu = Ppu::new();

        let background = BackgroundPixel {
            pattern: 1,
            palette: 0,
        };

        let sprite_zero = SpritePixel {
            pattern: 1,
            palette: 0,
            behind_background: false,
            is_sprite_zero: true,
            source_unit: Some(0),
        };

        // Opaque sprite 0 over opaque background can set the flag at x=254.
        assert!(ppu.should_set_sprite_zero_hit(
            254,
            background,
            sprite_zero,
        ));

        // The rightmost visible pixel is explicitly excluded by the PPU.
        assert!(!ppu.should_set_sprite_zero_hit(
            255,
            background,
            sprite_zero,
        ));

        let transparent_background = BackgroundPixel {
            pattern: 0,
            ..background
        };
        assert!(!ppu.should_set_sprite_zero_hit(
            10,
            transparent_background,
            sprite_zero,
        ));

        let transparent_sprite = SpritePixel {
            pattern: 0,
            ..sprite_zero
        };
        assert!(!ppu.should_set_sprite_zero_hit(
            10,
            background,
            transparent_sprite,
        ));

        let other_sprite = SpritePixel {
            is_sprite_zero: false,
            ..sprite_zero
        };
        assert!(!ppu.should_set_sprite_zero_hit(
            10,
            background,
            other_sprite,
        ));

        // A hit can be reported only once until the pre-render clear.
        ppu.set_sprite_zero_hit_flag(true);
        assert!(!ppu.should_set_sprite_zero_hit(
            10,
            background,
            sprite_zero,
        ));
    }

    #[test]
    fn pre_render_dot_one_clears_sprite_zero_hit() {
        let mut ppu = Ppu::new();

        ppu.set_sprite_zero_hit_flag(true);
        assert!(ppu.sprite_zero_hit_flag());

        ppu.scanline = NTSC_PRE_RENDER_SCANLINE;
        ppu.dot = 1;

        let _ = ppu.tick();

        assert!(!ppu.sprite_zero_hit_flag());
    }

    #[test]
    fn pre_render_dot_zero_does_not_clear_status_flags() {
        let mut ppu = Ppu::new();

        ppu.status =
            STATUS_VBLANK
                | STATUS_SPRITE_OVERFLOW
                | STATUS_SPRITE_ZERO_HIT;
        ppu.scanline = NTSC_PRE_RENDER_SCANLINE;
        ppu.dot = 0;

        let _ = ppu.tick();

        assert!(ppu.vblank_flag());
        assert!(ppu.sprite_overflow_flag());
        assert!(ppu.sprite_zero_hit_flag());
    }

    #[test]
    fn read_ppustatus_does_not_clear_sprite_zero_hit() {
        let mut ppu = Ppu::new();

        ppu.set_sprite_zero_hit_flag(true);

        let _ = ppu.read_status();

        assert!(ppu.sprite_zero_hit_flag());
    }

    #[test]
    fn overflow_set_incremental_tail_and_diagonal_increment_for_n_and_m() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 20;
        ppu.dot = 65;

        // Make only 9 sprites in range in Y

        // Set to 200 (0xC8) to make rest of them not considered in range
        ppu.oam.fill(
            200,
        );

        // Exactly first 9 sprites in range.
        for sprite in 0..9usize {
            let base =
                sprite
                    * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] =
                20;

            ppu.oam[base + 1] =
                200;

            ppu.oam[base + 2] =
                200;

            ppu.oam[base + 3] =
                200;
        }

        while !ppu.sprite_evaluation
        .secondary_full {
            let _ = ppu.tick();
        }

        assert!(
            !ppu.sprite_overflow_flag()
        );

        assert_eq!(ppu.sprite_evaluation.n, 8);
        assert_eq!(ppu.sprite_evaluation.m, 0);

        // Tick twice to verify overflow, but still in-range
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert!(
            ppu.sprite_overflow_flag()
        );

        assert_eq!(ppu.sprite_evaluation.n, 8);
        assert_eq!(ppu.sprite_evaluation.m, 1);

        assert_eq!(ppu.sprite_evaluation
        .overflow_tail_reads_remaining, 3);

        // Tick twice still sequential incremental because still have tail reads remaining
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert_eq!(ppu.sprite_evaluation
        .overflow_tail_reads_remaining, 2);

        assert_eq!(ppu.sprite_evaluation.n, 8);
        assert_eq!(ppu.sprite_evaluation.m, 2);

        // Tick twice still sequential incremental because still have tail reads remaining
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert_eq!(ppu.sprite_evaluation
        .overflow_tail_reads_remaining, 1);

        assert_eq!(ppu.sprite_evaluation.n, 8);
        assert_eq!(ppu.sprite_evaluation.m, 3);

        // Tick twice still sequential incremental because still have tail reads remaining
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert_eq!(ppu.sprite_evaluation
        .overflow_tail_reads_remaining, 0);

        assert_eq!(ppu.sprite_evaluation.n, 9);
        assert_eq!(ppu.sprite_evaluation.m, 0);

        // Next Tick twice become diagonal increment
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert_eq!(ppu.sprite_evaluation
        .overflow_tail_reads_remaining, 0);

        assert_eq!(ppu.sprite_evaluation.n, 10);
        assert_eq!(ppu.sprite_evaluation.m, 1);

    }

    #[test]
    fn sprite_overflow_can_false_positive_because_tile_considered_y() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 20;
        ppu.dot = 65;

        ppu.oam.fill(
            200,
        );

        // Exactly 8 actually visible sprites.
        for sprite in 0..8usize {
            let base =
                sprite
                    * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] =
                20;
        }

        // Sprite 8 truly out-of-range.
        ppu.oam[
            8 * OAM_BYTES_PER_SPRITE
        ] = 200;

        // Sprite 9 also truly out-of-range.
        let sprite_9 =
            9 * OAM_BYTES_PER_SPRITE;

        ppu.oam[sprite_9] =
            200;

        // False positive: sprite 9 is actually out-of-range, but after
        // sprite 8 causes the diagonal increment, sprite 9's TILE byte is
        // read as if it were a Y byte. Because that TILE value is in-range,
        // the overflow flag is set incorrectly.
        ppu.oam[sprite_9 + 1] =
            20;

        while !ppu.sprite_evaluation
        .secondary_full {
            let _ = ppu.tick();
        }

        // Sprite 8 truly out-of-range, so still not trigger overflow flag.

        assert!(
            !ppu.sprite_overflow_flag()
        );

        assert_eq!(ppu.sprite_evaluation.n, 8);
        assert_eq!(ppu.sprite_evaluation.m, 0);

        // Tick twice: sprite 8's Y is out-of-range, so the address advances
        // diagonally from (n=8, m=0) to (n=9, m=1).
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert_eq!(ppu.sprite_evaluation.n, 9);
        assert_eq!(ppu.sprite_evaluation.m, 1);

        assert!(
            !ppu.sprite_overflow_flag()
        );

        // Tick twice: sprite 9's TILE byte is misread as a Y byte and looks
        // in-range, producing the false positive.
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert!(
            ppu.sprite_overflow_flag()
        );

    }

    #[test]
    fn sprite_overflow_can_false_negative_because_in_range_y_is_skipped() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 20;
        ppu.dot = 65;

        // Make all bytes out-of-range by default.
        ppu.oam.fill(
            200,
        );

        // The first eight sprites are genuinely in-range and fill
        // secondary OAM.
        for sprite in 0..8usize {
            let base =
                sprite
                    * OAM_BYTES_PER_SPRITE;

            ppu.oam[base] = 20;
        }

        // Sprite 8 is genuinely out-of-range, so its Y check takes the
        // overflow scanner into the diagonal path.
        let sprite_8 =
            8 * OAM_BYTES_PER_SPRITE;

        ppu.oam[sprite_8] = 200;

        // Sprite 9 is genuinely in-range, but its Y byte is skipped.
        // The diagonal scanner reads sprite 9's TILE byte instead, and
        // that byte is out-of-range. Therefore the real in-range sprite
        // is missed and the overflow flag remains clear: false negative.
        let sprite_9 =
            9 * OAM_BYTES_PER_SPRITE;

        ppu.oam[sprite_9] = 20;
        ppu.oam[sprite_9 + 1] = 200;

        while !ppu.sprite_evaluation
            .secondary_full
        {
            let _ = ppu.tick();
        }

        assert!(
            !ppu.sprite_overflow_flag()
        );

        // Check sprite 8 Y: out-of-range.
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert_eq!(
            ppu.sprite_evaluation.n,
            9,
        );

        assert_eq!(
            ppu.sprite_evaluation.m,
            1,
        );

        // Check sprite 9 TILE as the diagonal Y candidate.
        let _ = ppu.tick();
        let _ = ppu.tick();

        assert!(
            !ppu.sprite_overflow_flag()
        );

        assert_eq!(
            ppu.sprite_evaluation.n,
            10,
        );

        assert_eq!(
            ppu.sprite_evaluation.m,
            2,
        );
    }

    #[test]
    fn sprite_fetch_row_8x8_normal() {
        let mut ppu =
            Ppu::new();

        ppu.scanline =
            22;

        // Y=20 means row 2.
        assert_eq!(
            ppu.sprite_fetch_row(
                20,
                0,
            ),
            2
        );
    }

    #[test]
    fn sprite_fetch_row_8x8_vertical_flip() {
        let mut ppu =
            Ppu::new();

        ppu.scanline =
            22;

        // Normal row = 2.
        //
        // Vertical flip:
        // 7 - 2 = 5.
        assert_eq!(
            ppu.sprite_fetch_row(
                20,
                SPRITE_ATTRIBUTE_VERTICAL_FLIP,
            ),
            5
        );
    }

    #[test]
    fn sprite_fetch_row_8x16_normal() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(
            CTRL_SPRITE_SIZE,
        );

        ppu.scanline =
            30;

        assert_eq!(
            ppu.sprite_fetch_row(
                20,
                0,
            ),
            10
        );
    }

    #[test]
    fn sprite_fetch_row_8x16_vertical_flip() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(
            CTRL_SPRITE_SIZE,
        );

        ppu.scanline =
            30;

        // Normal row = 10.
        //
        // 15 - 10 = 5.
        assert_eq!(
            ppu.sprite_fetch_row(
                20,
                SPRITE_ATTRIBUTE_VERTICAL_FLIP,
            ),
            5
        );
    }

    #[test]
    fn sprite_8x8_pattern_address_tile_69_row_1() {
        let ppu =
            Ppu::new();

        let low =
            ppu.sprite_pattern_low_address_8x8(
                0x69,
                1,
            );

        assert_eq!(
            low,
            0x0691
        );

        assert_eq!(
            low + 8,
            0x0699
        );
    }

    #[test]
    fn sprite_8x8_pattern_address_tile_69_row_1_1000_pattern_table() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(
            CTRL_SPRITE_PATTERN_TABLE,
        );

        let low =
            ppu.sprite_pattern_low_address_8x8(
                0x69,
                1,
            );

        assert_eq!(
            low,
            0x1691
        );

        assert_eq!(
            low + 8,
            0x1699
        );
    }

    #[test]
    fn sprite_8x16_using_two_consecutive_tiles() {
        let ppu =
            Ppu::new();

        assert_eq!(
            ppu.sprite_pattern_low_address_8x16(
                0x20,
                0,
            ),
            0x0200
        );

        assert_eq!(
            ppu.sprite_pattern_low_address_8x16(
                0x20,
                7,
            ),
            0x0207
        );

        assert_eq!(
            ppu.sprite_pattern_low_address_8x16(
                0x20,
                8,
            ),
            0x0210
        );

        assert_eq!(
            ppu.sprite_pattern_low_address_8x16(
                0x20,
                15,
            ),
            0x0217
        );
    }

    #[test]
    fn sprite_8x16_bank_1_using_two_consecutive_tiles() {
        let ppu = 
            Ppu::new();

        assert_eq!(
            ppu.sprite_pattern_low_address_8x16(
                0x21,
                0,
            ),
            0x1200
        );

        assert_eq!(
            ppu.sprite_pattern_low_address_8x16(
                0x21,
                8,
            ),
            0x1210
        );
    }

    #[test]
    fn sprite_8x16_ignores_ctrl_sprite_pattern_table() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(
            CTRL_SPRITE_SIZE
                | CTRL_SPRITE_PATTERN_TABLE,
        );

        ppu.scanline =
            20;

        // In 8x16 mode, PPUCTRL.3 is ignored.
        // The even tile index selects pattern table $0000.
        assert_eq!(
            ppu.sprite_pattern_low_address(
                20,
                0x20,
                0,
            ),
            0x0200
        );
    }

    #[test]
    fn vertical_flip_8x16_also_swaps_upper_lower_tile() {
        let mut ppu =
            Ppu::new();

        ppu.write_ctrl(
            CTRL_SPRITE_SIZE,
        );

        ppu.scanline =
            20;

        let row =
            ppu.sprite_fetch_row(
                20,
                SPRITE_ATTRIBUTE_VERTICAL_FLIP,
            );

        assert_eq!(
            row,
            15
        );

        assert_eq!(
            ppu.sprite_pattern_low_address_8x16(
                0x20,
                row,
            ),
            0x0217
        );
    }

    #[test]
    fn sprite_fetch_read_secondary_oam_reads_y_tile_attr_x() {
        let mut ppu =
            Ppu::new();

        ppu.secondary_oam[0] =
            10;

        ppu.secondary_oam[1] =
            0x22;

        ppu.secondary_oam[2] =
            0x80;

        ppu.secondary_oam[3] =
            50;

        assert_eq!(
            ppu.sprite_fetch_read_secondary_oam(
                0,
                1,
            ),
            10
        );

        assert_eq!(
            ppu.sprite_fetch_read_secondary_oam(
                0,
                2,
            ),
            0x22
        );

        assert_eq!(
            ppu.sprite_fetch_read_secondary_oam(
                0,
                3,
            ),
            0x80
        );

        for cycle in 4..=8 {
            assert_eq!(
                ppu.sprite_fetch_read_secondary_oam(
                    0,
                    cycle,
                ),
                50
            );
        }
    }

    #[test]
    fn sprite_fetch_one_slot_reads_pattern_low_high() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            11;

        ppu.dot =
            257;

        ppu.secondary_oam[0] =
            10;

        ppu.secondary_oam[1] =
            0x69;

        ppu.secondary_oam[2] =
            0x00;

        ppu.secondary_oam[3] =
            50;

        ppu.secondary_oam_sprite_count =
            1;

        let mut addresses =
            Vec::new();

        for _ in 0..8 {
            let _ =
                ppu.tick_with_memory(
                    |address| {
                        addresses.push(
                            address,
                        );

                        match address {
                            0x0691 => 0xAA,
                            0x0699 => 0x55,
                            _ => 0,
                        }
                    },
                );
        }

        assert_eq!(
            ppu.dot(),
            265
        );

        assert_eq!(
            ppu.sprite_fetch_slots[0].y,
            10
        );

        assert_eq!(
            ppu.sprite_fetch_slots[0].tile,
            0x69
        );

        assert_eq!(
            ppu.sprite_fetch_slots[0].x,
            50
        );

        assert_eq!(
            ppu.sprite_fetch_slots[0]
                .pattern_low,
            0xAA
        );

        assert_eq!(
            ppu.sprite_fetch_slots[0]
                .pattern_high,
            0x55
        );

        assert_eq!(
            addresses.len(),
            4
        );

        assert_eq!(
            addresses[
                addresses.len() - 2
            ],
            0x0691
        );

        assert_eq!(
            addresses[
                addresses.len() - 1
            ],
            0x0699
        );

    }

    #[test]
    fn empty_sprite_fetch_slot_results_in_pattern_zero() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline =
            10;

        ppu.dot =
            265; // slot 1

        ppu.secondary_oam_sprite_count =
            1;

        for _ in 0..8 {
            let _ =
                ppu.tick_with_memory(
                    |_| 0xFF,
                );
        }

        assert!(
            !ppu.sprite_fetch_slots[1]
                .active
        );

        assert_eq!(
            ppu.sprite_fetch_slots[1]
                .pattern_low,
            0
        );

        assert_eq!(
            ppu.sprite_fetch_slots[1]
                .pattern_high,
            0
        );
    }

    #[test]
    fn sprite_output_unit_loads_sprite_fetch() {
        let mut ppu = Ppu::new();

        ppu.sprite_fetch_slots[0] =
            SpriteFetchSlot {
                pattern_low:
                    0b1010_0101,

                pattern_high:
                    0b0101_1010,

                x: 20,
                attributes: 0,

                active: true,
                is_sprite_zero: true,

                ..Default::default()
            };

        ppu.load_sprite_output_unit(
            0,
        );

        let unit = ppu.sprite_output_units[0];

        assert_eq!(
            unit.pattern_low,
            0b1010_0101
        );

        assert_eq!(
            unit.pattern_high,
            0b0101_1010
        );

        assert_eq!(
            unit.x_counter,
            20
        );

        assert!(unit.active);

        assert!(unit.is_sprite_zero);

    }

    #[test]
    fn sprite_output_unit_reverses_patterns_for_horizontal_flip() {
        let mut ppu = Ppu::new();

        ppu.sprite_fetch_slots[0] =
            SpriteFetchSlot {
                pattern_low:
                    0b1100_1010,

                pattern_high:
                    0b0011_0110,

                x: 7,
                attributes:
                    SPRITE_ATTRIBUTE_HORIZONTAL_FLIP,

                active: true,
                is_sprite_zero: false,

                ..Default::default()
            };

        ppu.load_sprite_output_unit(
            0,
        );

        let unit = ppu.sprite_output_units[0];

        assert_eq!(
            unit.pattern_low,
            0b0101_0011
        );

        assert_eq!(
            unit.pattern_high,
            0b0110_1100
        );

        assert_eq!(unit.x_counter, 7);
        assert_eq!(
            unit.attributes,
            SPRITE_ATTRIBUTE_HORIZONTAL_FLIP
        );
        assert!(unit.active);
        assert!(!unit.is_sprite_zero);
    }

    #[test]
    fn sprite_pixel_from_unit_decodes_pattern_and_metadata() {
        let mut ppu = Ppu::new();

        ppu.sprite_output_units[2] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                pattern_high:
                    0b1000_0000,

                x_counter: 0,
                attributes:
                    0b0000_0011
                    | SPRITE_ATTRIBUTE_PRIORITY,

                active: true,
                is_sprite_zero: true,
            };

        let pixel =
            ppu.sprite_pixel_from_unit(
                2,
            );

        assert_eq!(pixel.pattern(), 3);
        assert_eq!(pixel.palette(), 3);
        assert!(pixel.behind_background());
        assert!(pixel.is_sprite_zero());
        assert_eq!(pixel.source_unit(), Some(2));
        assert!(!pixel.is_transparent());

        ppu.sprite_output_units[2]
            .pattern_high = 0;

        let pixel =
            ppu.sprite_pixel_from_unit(
                2,
            );

        assert_eq!(pixel.pattern(), 1);

        ppu.sprite_output_units[2]
            .pattern_low = 0;

        ppu.sprite_output_units[2]
            .pattern_high = 0b1000_0000;

        let pixel =
            ppu.sprite_pixel_from_unit(
                2,
            );

        assert_eq!(pixel.pattern(), 2);

        ppu.sprite_output_units[2]
            .pattern_high = 0;

        let pixel =
            ppu.sprite_pixel_from_unit(
                2,
            );

        assert_eq!(pixel.pattern(), 0);
        assert!(pixel.is_transparent());
        assert_eq!(pixel.source_unit(), None);
    }

    #[test]
    fn sprite_pixel_from_unit_is_transparent_before_output_starts() {
        let mut ppu = Ppu::new();

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                active: false,
                ..Default::default()
            };

        assert_eq!(
            ppu.sprite_pixel_from_unit(
                0,
            ),
            SpritePixel::default()
        );

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                x_counter: 1,
                active: true,
                ..Default::default()
            };

        assert_eq!(
            ppu.sprite_pixel_from_unit(
                0,
            ),
            SpritePixel::default()
        );
    }

    #[test]
    fn lower_sprite_output_unit_takes_priority_over_higher() {
        let mut ppu = Ppu::new();

        // Unit 0 → opaque pattern 1.
        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                x_counter: 0,
                active: true,
                ..Default::default()
            };

        // Unit 1 → opaque pattern 2.
        ppu.sprite_output_units[1] =
            SpriteOutputUnit {
                pattern_high:
                    0b1000_0000,

                x_counter: 0,
                active: true,
                ..Default::default()
            };

        let pixel =
            ppu.select_sprite_pixel();

        assert_eq!(pixel.source_unit(), Some(0));
        assert_eq!(pixel.pattern(), 1);
    }

    #[test]
    fn non_transparent_sprite_pixel_takes_priority_over_transparent() {
        let mut ppu = Ppu::new();

        // Unit 0 → transparent pattern.
        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low: 0,

                x_counter: 0,
                active: true,
                ..Default::default()
            };

        // Unit 1 → opaque pattern 2.
        ppu.sprite_output_units[1] =
            SpriteOutputUnit {
                pattern_high:
                    0b1000_0000,

                x_counter: 0,
                active: true,
                ..Default::default()
            };

        let pixel =
            ppu.select_sprite_pixel();

        assert_eq!(pixel.source_unit(), Some(1));
        assert_eq!(pixel.pattern(), 2);
    }

    #[test]
    fn lower_sprite_unit_wins_before_background_priority() {
        let mut ppu = Ppu::new();

        // Lower OAM/index sprite, but marked behind background.
        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                attributes:
                    SPRITE_ATTRIBUTE_PRIORITY,

                x_counter: 0,
                active: true,

                ..Default::default()
            };

        // Higher sprite, front priority.
        ppu.sprite_output_units[1] =
            SpriteOutputUnit {
                pattern_high:
                    0b1000_0000,

                attributes: 0,

                x_counter: 0,
                active: true,

                ..Default::default()
            };

        let pixel =
            ppu.select_sprite_pixel();

        assert_eq!(
            pixel.source_unit(),
            Some(0)
        );

        assert!(
            pixel.behind_background()
        );
    }

    #[test]
    fn sprite_output_have_palette_id() {
        let mut ppu = Ppu::new();

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                attributes:
                    0b0000_0010,

                x_counter: 0,
                active: true,

                ..Default::default()
            };

        let pixel =
            ppu.select_sprite_pixel();

        assert_eq!(
            pixel.palette(),
            2
        );
    }

    #[test]
    fn sprite_x_zero_starts_output_at_visible_dot_one() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 10;
        ppu.dot = 1;

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                x_counter: 0,
                active: true,

                ..Default::default()
            };

        let _ =
            ppu.tick();

        assert_eq!(
            ppu.current_sprite_pixel()
                .pattern(),
            1
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .source_unit(),
            Some(0)
        );
    }

    #[test]
    fn sprite_x_one_starts_output_at_visible_dot_two() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 10;
        ppu.dot = 1;

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                x_counter: 1,
                active: true,

                ..Default::default()
            };

        // dot 1 -> still default pixel
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.current_sprite_pixel()
                .pattern(),
            0
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .is_transparent(),
            true
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .source_unit(),
            None
        );

        assert_eq!(
            ppu.sprite_output_units[0]
                .x_counter,
            0
        );

        // dot 2 -> sprite pixel now from unit 0
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.current_sprite_pixel()
                .pattern(),
            1
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .source_unit(),
            Some(0)
        );

    }

    #[test]
    fn sprite_x_255_starts_output_at_visible_dot_256() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 10;
        ppu.dot = 1;

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                x_counter: 255,
                active: true,

                ..Default::default()
            };

        for _ in 1..=255 {
            let _ =
                ppu.tick();
        }

        assert_eq!(
            ppu.current_sprite_pixel()
                .pattern(),
            0
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .is_transparent(),
            true
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .source_unit(),
            None
        );

        assert_eq!(
            ppu.sprite_output_units[0]
                .x_counter,
            0
        );

        // dot 256 -> sprite pixel now from unit 0
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.current_sprite_pixel()
                .pattern(),
            1
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .source_unit(),
            Some(0)
        );

    }

    #[test]
    fn sprite_pattern_only_produces_eight_pixels() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 10;
        ppu.dot = 1;

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0xFF,

                pattern_high:
                    0x00,

                x_counter: 0,
                active: true,

                ..Default::default()
            };

        for _ in 0..8 {
            let _ =
                ppu.tick();

            assert_eq!(
                ppu.current_sprite_pixel()
                    .pattern(),
                1
            );
        }

        // Dot 9.
        let _ =
            ppu.tick();

        assert!(
            ppu.current_sprite_pixel()
                .is_transparent()
        );
    }

    #[test]
    fn horizontal_flip_moves_left_pixel_to_right() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 10;
        ppu.dot = 1;

        ppu.sprite_fetch_slots[0] =
            SpriteFetchSlot {
                pattern_low:
                    0b1000_0000,

                pattern_high:
                    0,

                x: 0,

                attributes:
                    SPRITE_ATTRIBUTE_HORIZONTAL_FLIP,

                active: true,

                ..Default::default()
            };

        ppu.load_sprite_output_unit(
            0,
        );

        // First 7 pixels must be transparent.
        for _ in 0..7 {
            let _ =
                ppu.tick();

            assert!(
                ppu.current_sprite_pixel()
                    .is_transparent()
            );
        }

        // Pixel 8.
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.current_sprite_pixel()
                .pattern(),
            1
        );
    }

    #[test]
    fn background_left_mask_hides_only_the_first_eight_pixels() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_BACKGROUND);

        ppu.current_background_pixel = BackgroundPixel {
            pattern: 1,
            palette: 0,
        };

        assert!(
            ppu.effective_background_pixel(0)
                .is_transparent()
        );

        assert_eq!(
            ppu.effective_background_pixel(8)
                .pattern(),
            1
        );
    }

    #[test]
    fn step_pixel_compositor_selects_source_and_palette_by_priority() {
        let mut ppu = Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_BACKGROUND_LEFT
                | MASK_SHOW_SPRITES
                | MASK_SHOW_SPRITES_LEFT,
        );
        ppu.scanline = 10;
        ppu.dot = 20;

        ppu.current_background_pixel = BackgroundPixel {
            pattern: 1,
            palette: 0,
        };
        ppu.current_sprite_pixel = SpritePixel {
            pattern: 2,
            palette: 1,
            behind_background: false,
            is_sprite_zero: false,
            source_unit: Some(0),
        };

        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Sprite,
        );
        assert_eq!(
            ppu.current_composited_pixel().palette_address(),
            0x3F16,
        );

        // An opaque background hides an opaque sprite marked behind it.
        ppu.current_sprite_pixel = SpritePixel {
            behind_background: true,
            ..ppu.current_sprite_pixel
        };
        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Background,
        );
        assert_eq!(
            ppu.current_composited_pixel().palette_address(),
            0x3F01,
        );

        // Sprite-zero hit is detected even when sprite 0 is behind BG.
        ppu.current_sprite_pixel = SpritePixel {
            is_sprite_zero: true,
            ..ppu.current_sprite_pixel
        };
        ppu.step_pixel_compositor();

        assert!(ppu.sprite_zero_hit_flag());
        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Background,
        );
    }

    #[test]
    fn step_pixel_compositor_handles_transparency_and_layer_masks() {
        let mut ppu = Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_BACKGROUND_LEFT
                | MASK_SHOW_SPRITES
                | MASK_SHOW_SPRITES_LEFT,
        );
        ppu.scanline = 10;
        ppu.dot = 20;

        ppu.current_background_pixel = BackgroundPixel::default();
        ppu.current_sprite_pixel = SpritePixel::default();
        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel(),
            CompositedPixel::default(),
        );

        // Only opaque BG: select the background palette entry.
        ppu.current_background_pixel = BackgroundPixel {
            pattern: 3,
            palette: 2,
        };
        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Background,
        );
        assert_eq!(
            ppu.current_composited_pixel().palette_address(),
            0x3F0B,
        );

        // Only opaque sprite: select the sprite palette entry.
        ppu.current_background_pixel = BackgroundPixel::default();
        ppu.current_sprite_pixel = SpritePixel {
            pattern: 1,
            palette: 3,
            behind_background: true,
            is_sprite_zero: false,
            source_unit: Some(0),
        };
        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Sprite,
        );
        assert_eq!(
            ppu.current_composited_pixel().palette_address(),
            0x3F1D,
        );

        // Disable both layers: output falls back to universal backdrop.
        ppu.write_mask(0);
        ppu.current_background_pixel = BackgroundPixel {
            pattern: 1,
            palette: 0,
        };
        ppu.current_sprite_pixel = SpritePixel {
            pattern: 1,
            palette: 0,
            behind_background: false,
            is_sprite_zero: false,
            source_unit: Some(0),
        };
        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel(),
            CompositedPixel::default(),
        );
    }

    #[test]
    fn step_pixel_compositor_applies_each_left_edge_mask() {
        let mut ppu = Ppu::new();

        ppu.scanline = 10;
        ppu.dot = 1; // Visible x = 0.
        ppu.current_background_pixel = BackgroundPixel {
            pattern: 1,
            palette: 0,
        };
        ppu.current_sprite_pixel = SpritePixel {
            pattern: 1,
            palette: 1,
            behind_background: false,
            is_sprite_zero: false,
            source_unit: Some(0),
        };

        // Main layer enables without left enables hide both pixels at x=0.
        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_SPRITES,
        );
        ppu.step_pixel_compositor();
        assert_eq!(
            ppu.current_composited_pixel(),
            CompositedPixel::default(),
        );

        // Background left enable reveals BG while sprite left remains clipped.
        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_BACKGROUND_LEFT
                | MASK_SHOW_SPRITES,
        );
        ppu.step_pixel_compositor();
        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Background,
        );

        // Sprite left enable reveals sprite while BG left remains clipped.
        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_SPRITES
                | MASK_SHOW_SPRITES_LEFT,
        );
        ppu.step_pixel_compositor();
        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Sprite,
        );
    }

    #[test]
    fn step_pixel_compositor_masks_sprite_zero_hit_and_keeps_it_sticky() {
        for mask in [
            MASK_SHOW_BACKGROUND,
            MASK_SHOW_SPRITES,
        ] {
            let mut ppu = Ppu::new();
            ppu.write_mask(mask);
            ppu.scanline = 10;
            ppu.dot = 9; // x = 8, outside the left-edge clipping region.
            ppu.current_background_pixel = BackgroundPixel {
                pattern: 1,
                palette: 0,
            };
            ppu.current_sprite_pixel = SpritePixel {
                pattern: 1,
                palette: 0,
                behind_background: false,
                is_sprite_zero: true,
                source_unit: Some(0),
            };

            ppu.step_pixel_compositor();

            assert!(!ppu.sprite_zero_hit_flag());
        }

        let mut ppu = Ppu::new();
        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_SPRITES,
        );
        ppu.scanline = 10;
        ppu.dot = 1; // x = 0.
        ppu.current_background_pixel = BackgroundPixel {
            pattern: 1,
            palette: 0,
        };
        ppu.current_sprite_pixel = SpritePixel {
            pattern: 1,
            palette: 0,
            behind_background: false,
            is_sprite_zero: true,
            source_unit: Some(0),
        };

        // Both left-edge enables are clear, so the effective pixels are
        // transparent and cannot set sprite-zero hit.
        ppu.step_pixel_compositor();
        assert!(!ppu.sprite_zero_hit_flag());

        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_BACKGROUND_LEFT
                | MASK_SHOW_SPRITES
                | MASK_SHOW_SPRITES_LEFT,
        );
        ppu.step_pixel_compositor();
        assert!(ppu.sprite_zero_hit_flag());

        // Later non-overlapping pixels do not clear a hit already latched.
        ppu.current_background_pixel = BackgroundPixel::default();
        ppu.step_pixel_compositor();
        assert!(ppu.sprite_zero_hit_flag());
    }

    #[test]
    fn step_pixel_compositor_clears_stale_output_outside_visible_pixels() {
        let mut ppu = Ppu::new();

        ppu.current_composited_pixel = CompositedPixel {
            source: PixelSource::Sprite,
            palette_address: 0x3F16,
        };
        ppu.scanline = 10;
        ppu.dot = 0;

        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel(),
            CompositedPixel::default(),
        );

        // x=255 is visible and composited, but sprite-zero hit is excluded.
        ppu.write_mask(
            MASK_SHOW_BACKGROUND
                | MASK_SHOW_BACKGROUND_LEFT
                | MASK_SHOW_SPRITES
                | MASK_SHOW_SPRITES_LEFT,
        );
        ppu.dot = 256;
        ppu.current_background_pixel = BackgroundPixel {
            pattern: 1,
            palette: 0,
        };
        ppu.current_sprite_pixel = SpritePixel {
            pattern: 1,
            palette: 0,
            behind_background: false,
            is_sprite_zero: true,
            source_unit: Some(0),
        };

        ppu.step_pixel_compositor();

        assert_eq!(
            ppu.current_composited_pixel().source(),
            PixelSource::Sprite,
        );
        assert!(!ppu.sprite_zero_hit_flag());
    }

    #[test]
    fn composite_pixels_covers_transparency_and_priority_cases() {
        let ppu = Ppu::new();

        let transparent_background =
            BackgroundPixel::default();
        let transparent_sprite =
            SpritePixel::default();

        let opaque_background =
            BackgroundPixel {
                pattern: 1,
                palette: 2,
            };
        let opaque_sprite =
            SpritePixel {
                pattern: 2,
                palette: 1,
                behind_background: false,
                is_sprite_zero: false,
                source_unit: Some(0),
            };
        let behind_sprite =
            SpritePixel {
                behind_background: true,
                ..opaque_sprite
            };

        // Both transparent: select the universal backdrop entry.
        assert_eq!(
            ppu.composite_pixels(
                transparent_background,
                transparent_sprite,
            ),
            CompositedPixel::default(),
        );

        let transparent_sprite_behind =
            SpritePixel {
                behind_background: true,
                ..transparent_sprite
            };

        assert_eq!(
            ppu.composite_pixels(
                transparent_background,
                transparent_sprite_behind,
            ),
            CompositedPixel::default(),
        );

        // Opaque background and transparent sprite: select background.
        let background_only =
            ppu.composite_pixels(
                opaque_background,
                transparent_sprite,
            );

        assert_eq!(
            background_only.source(),
            PixelSource::Background,
        );
        assert_eq!(
            background_only.palette_address(),
            0x3F09,
        );

        let background_with_behind_transparent_sprite =
            ppu.composite_pixels(
                opaque_background,
                transparent_sprite_behind,
            );

        assert_eq!(
            background_with_behind_transparent_sprite.source(),
            PixelSource::Background,
        );
        assert_eq!(
            background_with_behind_transparent_sprite.palette_address(),
            0x3F09,
        );

        // Transparent background and opaque sprite: select sprite.
        let sprite_only =
            ppu.composite_pixels(
                transparent_background,
                opaque_sprite,
            );

        assert_eq!(
            sprite_only.source(),
            PixelSource::Sprite,
        );
        assert_eq!(
            sprite_only.palette_address(),
            0x3F16,
        );

        let behind_sprite_with_transparent_background =
            ppu.composite_pixels(
                transparent_background,
                behind_sprite,
            );

        assert_eq!(
            behind_sprite_with_transparent_background.source(),
            PixelSource::Sprite,
        );
        assert_eq!(
            behind_sprite_with_transparent_background.palette_address(),
            0x3F16,
        );

        // If both are opaque, a behind-background sprite loses.
        let background_in_front =
            ppu.composite_pixels(
                opaque_background,
                behind_sprite,
            );

        assert_eq!(
            background_in_front.source(),
            PixelSource::Background,
        );
        assert_eq!(
            background_in_front.palette_address(),
            0x3F09,
        );

        // An in-front sprite wins when both pixels are opaque.
        let sprite_in_front =
            ppu.composite_pixels(
                opaque_background,
                opaque_sprite,
            );

        assert_eq!(
            sprite_in_front.source(),
            PixelSource::Sprite,
        );
        assert_eq!(
            sprite_in_front.palette_address(),
            0x3F16,
        );
    }

    #[test]
    fn sprites_left_mask_hides_only_the_first_eight_pixels() {
        let mut ppu = Ppu::new();

        ppu.write_mask(MASK_SHOW_SPRITES);

        ppu.current_sprite_pixel = SpritePixel {
            pattern: 1,
            palette: 0,
            behind_background: false,
            is_sprite_zero: true,
            source_unit: Some(0),
        };

        assert!(
            ppu.effective_sprite_pixel(0)
                .is_transparent()
        );

        assert_eq!(
            ppu.effective_sprite_pixel(8)
                .pattern(),
            1
        );
    }

    #[test]
    fn sprite_pixel_to_palette_address() {
        let pixel =
            SpritePixel {
                pattern: 3,
                palette: 2,

                behind_background: false,
                is_sprite_zero: false,

                source_unit:
                    Some(0),
            };

        assert_eq!(
            Ppu::sprite_palette_address(
                pixel,
            ),
            Some(0x3F1B)
        );

        assert_eq!(Ppu::sprite_palette_address(
            SpritePixel::default(),
        ), None);
    }

    #[test]
    fn fetched_sprite_can_produce_pixel_on_next_scanline() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 10;
        ppu.dot = 257;

        ppu.secondary_oam[0] =
            10; // Y

        ppu.secondary_oam[1] =
            0; // tile

        ppu.secondary_oam[2] =
            0; // attr

        ppu.secondary_oam[3] =
            0; // X

        ppu.secondary_oam_sprite_count =
            1;

        // Dots 257–320 = 64 dots.
        for _ in 0..64 {
            let _ =
                ppu.tick_with_memory(
                    |address| {
                        match address {
                            0x0000 =>
                                0b1000_0000,

                            0x0008 =>
                                0,

                            _ => 0,
                        }
                    },
                );
        }

        assert_eq!(
            ppu.dot(),
            321
        );

        // Ensure X from the sprite X byte is loaded into the output unit
        assert_eq!(
            ppu.sprite_output_units[0]
                .x_counter,
            0
        );

        // Finish current scanline:
        // dots 321..340 = 20 dots.
        for _ in 0..20 {
            let _ =
                ppu.tick();
        }

        assert_eq!(
            ppu.scanline(),
            11
        );

        assert_eq!(
            ppu.dot(),
            0
        );

        // Dot 0 is not visible.
        let _ =
            ppu.tick();

        assert_eq!(
            ppu.dot(),
            1
        );

        // Process dot 1
        let _ =
            ppu.tick();

        // It produces pattern 1 because we know address 0x0000 byte is 0b1000_0000 and address 0x0008 byte is 0, which produces pattern 1.
        assert_eq!(
            ppu.current_sprite_pixel()
                .pattern(),
            1
        );

        assert_eq!(
            ppu.current_sprite_pixel()
                .source_unit(),
            Some(0)
        );

    }

    #[test]
    fn background_only_decrements_sprite_counter_but_does_not_display_sprite() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND,
        );

        ppu.scanline = 10;
        ppu.dot = 1;

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                x_counter: 1,
                active: true,

                ..Default::default()
            };

        let _ =
            ppu.tick();

        assert_eq!(
            ppu.sprite_output_units[0]
                .x_counter,
            0
        );

        // But sprite display itself is disabled.
        assert!(
            ppu.current_sprite_pixel()
                .is_transparent()
        );
    }

    #[test]
    fn non_rendering_should_not_decrement_sprite_counter() {
        let mut ppu =
            Ppu::new();

        ppu.scanline = 10;
        ppu.dot = 1;

        ppu.sprite_output_units[0] =
            SpriteOutputUnit {
                pattern_low:
                    0b1000_0000,

                x_counter: 1,
                active: true,

                ..Default::default()
            };

        let _ =
            ppu.tick();

        assert_eq!(
            ppu.sprite_output_units[0]
                .x_counter,
            1
        );

        // And sprite display itself is disabled.
        assert!(
            ppu.current_sprite_pixel()
                .is_transparent()
        );

    }

    #[test]
    fn visible_sprite_output_window_only_dot_1_to_256() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_SPRITES,
        );

        ppu.scanline = 10;
        ppu.dot = 257;

        ppu.sprite_output_units[7]
            .x_counter =
            20;

        ppu.step_sprite_output();

        assert_eq!(
            ppu.sprite_output_units[7]
                .x_counter,
            20
        );
    }

    #[test]
    fn background_nametable_address_came_from_v() {
        let mut ppu =
            Ppu::new();

        ppu.v =
            0x0000;

        assert_eq!(
            ppu.background_nametable_address(),
            0x2000
        );

        ppu.v =
            0x0401;

        assert_eq!(
            ppu.background_nametable_address(),
            0x2401
        );
    }

    #[test]
    fn background_pattern_low_address_uses_table_tile_and_fine_y() {
        let mut ppu =
            Ppu::new();

        ppu.background.next_tile_id =
            0x12;
        ppu.v =
            0x5000;

        assert_eq!(
            ppu.background_pattern_low_address(),
            0x0125
        );

        ppu.write_ctrl(
            CTRL_BACKGROUND_PATTERN_TABLE,
        );
        ppu.background.next_tile_id =
            0xA7;
        ppu.v =
            0x3000;

        assert_eq!(
            ppu.background_pattern_low_address(),
            0x1A73
        );
    }

    #[test]
    fn attribute_quadrant_chooses_correct_two_palette_bits() {
        let mut ppu =
            Ppu::new();

        // bottom-right = 3
        // bottom-left  = 2
        // top-right    = 1
        // top-left     = 0
        let attribute =
            0b11_10_01_00;

        // coarse X=0, coarse Y=0:
        // top-left.
        ppu.v = 0;

        assert_eq!(
            ppu.background_palette_from_attribute(
                attribute,
            ),
            0
        );

        // coarse X = 2.
        ppu.v = 2;

        assert_eq!(
            ppu.background_palette_from_attribute(
                attribute,
            ),
            1
        );

        // coarse Y = 2.
        ppu.v =
            2 << 5;

        assert_eq!(
            ppu.background_palette_from_attribute(
                attribute,
            ),
            2
        );

        // coarse X=2, coarse Y=2.
        ppu.v =
            (2 << 5) | 2;

        assert_eq!(
            ppu.background_palette_from_attribute(
                attribute,
            ),
            3
        );
    }

    #[test]
    fn loading_background_tile_only_changes_low_byte_shifters() {
        let mut ppu =
            Ppu::new();

        ppu.background.pattern_shift_low =
            0xAB00;

        ppu.background.next_pattern_low =
            0x42;

        ppu.background.next_pattern_high =
            0x81;

        ppu.background.next_palette =
            0b10;

        ppu.load_background_shifters();

        assert_eq!(
            ppu.background.pattern_shift_low,
            0xAB42
        );

        assert_eq!(
            ppu.background.attribute_shift_low
                & 0x00FF,
            0x0000
        );

        assert_eq!(
            ppu.background.attribute_shift_high
                & 0x00FF,
            0x00FF
        );
    }

    #[test]
    fn fine_x_choose_different_background_bits() {
        let mut ppu =
            Ppu::new();

        ppu.background.pattern_shift_low =
            0b1001_0000_0000_0000;

        // fine X = 0:
        // bit 15 = 1.
        ppu.x = 0;

        assert_eq!(
            ppu.background_pixel_from_shifters()
                .pattern(),
            1
        );

        // fine X = 1:
        // bit 14 = 0.
        ppu.x = 1;

        assert_eq!(
            ppu.background_pixel_from_shifters()
                .pattern(),
            0
        );

        // fine X = 3:
        // bit 12 = 1.
        ppu.x = 3;

        assert_eq!(
            ppu.background_pixel_from_shifters()
                .pattern(),
            1
        );
    }

    #[test]
    fn background_fetch_reads_nametable_attribute_and_pattern_planes() {
        let mut ppu =
            Ppu::new();

        // This makes rendering_enabled true
        ppu.write_mask(
            MASK_SHOW_BACKGROUND,
        );

        ppu.scanline = 10;
        ppu.dot = 1;
        ppu.v = 0;

        let mut addresses =
            Vec::new();

        for _ in 0..8 {
            let _ =
                ppu.tick_with_memory(
                    |address| {
                        addresses.push(
                            address,
                        );

                        match address {
                            0x2000 => 0x69,
                            0x23C0 => 0x00,
                            0x0690 => 0xAA,
                            0x0698 => 0x55,
                            _ => 0,
                        }
                    },
                );
        }

        // The visible-pixel path also reads the palette for each dot.
        // Keep this test focused on the background fetch pipeline.
        addresses.retain(
            |address| {
                !(0x3F00..=0x3FFF)
                    .contains(address)
            },
        );

        assert_eq!(
            addresses,
            vec![
                0x2000,
                0x23C0,
                0x0690,
                0x0698,
            ]
        );

        assert_eq!(
            ppu.background.next_tile_id,
            0x69
        );

        assert_eq!(
            ppu.background.next_pattern_low,
            0xAA
        );

        assert_eq!(
            ppu.background.next_pattern_high,
            0x55
        );
    }

    #[test]
    fn horizontal_scroll_copy_only_changes_x_and_nametable_x() {
        let mut ppu =
            Ppu::new();

        ppu.v =
            0x7BE0;

        ppu.t =
            0x0415;

        let old_vertical =
            ppu.v
                & !HORIZONTAL_SCROLL_BITS_MASK;

        ppu.copy_horizontal_scroll_t_to_v();

        assert_eq!(
            ppu.v
                & HORIZONTAL_SCROLL_BITS_MASK,
            0x0415
        );

        assert_eq!(
            ppu.v
                & !HORIZONTAL_SCROLL_BITS_MASK,
            old_vertical
        );
    }

    #[test]
    fn vertical_scroll_copy_keeps_horizontal_bits() {
        let mut ppu =
            Ppu::new();

        ppu.v =
            0x0415;

        ppu.t =
            0x7320;

        let old_horizontal =
            ppu.v
                & HORIZONTAL_SCROLL_BITS_MASK;

        ppu.copy_vertical_scroll_t_to_v();

        assert_eq!(
            ppu.v
                & HORIZONTAL_SCROLL_BITS_MASK,
            old_horizontal
        );

        assert_eq!(
            ppu.v
                & VERTICAL_SCROLL_BITS_MASK,
            ppu.t
                & VERTICAL_SCROLL_BITS_MASK
        );
    }

    #[test]
    fn step_render_scroll_address_increments_vertical_scroll() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND,
        );

        ppu.scanline =
            10;

        ppu.dot =
            256;

        // fine Y = 2.
        ppu.v =
            2 << 12;

        ppu.step_render_scroll_address();

        assert_eq!(
            (ppu.v & FINE_Y_MASK)
                >> 12,
            3
        );
    }

    #[test]
    fn step_render_scroll_address_copies_horizontal_scroll() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND,
        );

        ppu.scanline =
            10;

        ppu.dot =
            257;

        ppu.v =
            0x0000;

        ppu.t =
            0x0417;

        ppu.step_render_scroll_address();

        assert_eq!(
            ppu.v
                & HORIZONTAL_SCROLL_BITS_MASK,
            0x0417
        );
    }

    #[test]
    fn step_render_scroll_address_copies_vertical_scroll() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_SHOW_BACKGROUND,
        );

        ppu.scanline =
            NTSC_PRE_RENDER_SCANLINE;

        ppu.dot =
            280;

        ppu.v =
            0x0000;

        ppu.t =
            0x7BE0;

        ppu.step_render_scroll_address();

        assert_eq!(
            ppu.v
                & VERTICAL_SCROLL_BITS_MASK,
            0x7BE0
        );
    }

    #[test]
    fn background_shifters_yield_pattern_and_palette() {
        let mut ppu =
            Ppu::new();

        ppu.x =
            0;

        ppu.background.pattern_shift_low =
            0x8000;

        ppu.background.pattern_shift_high =
            0x8000;

        // palette 2 = binary 10.
        ppu.background.attribute_shift_low =
            0x0000;

        ppu.background.attribute_shift_high =
            0x8000;

        let pixel =
            ppu.background_pixel_from_shifters();

        assert_eq!(
            pixel.pattern(),
            3
        );

        assert_eq!(
            pixel.palette(),
            2
        );
    }

    #[test]
    fn background_pixel_to_palette_address() {
        let pixel =
            BackgroundPixel {
                pattern: 3,
                palette: 2,
            };

        assert_eq!(
            Ppu::background_palette_address(
                pixel,
            ),
            Some(0x3F0B)
        );
    }

    #[test]
    fn apply_grayscale_keeps_only_grayscale_column() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_GRAYSCALE,
        );

        assert_eq!(
            ppu.apply_grayscale(0x25),
            0x20
        );
    }

    #[test]
    fn apply_grayscale_keeps_six_color_bits_when_disabled() {
        let ppu =
            Ppu::new();

        assert_eq!(
            ppu.apply_grayscale(0xE5),
            0x25
        );
    }

    #[test]
    fn frame_pixel_from_composited_reads_palette_applies_grayscale_and_emphasis() {
        let mut ppu =
            Ppu::new();

        ppu.write_mask(
            MASK_GRAYSCALE
                | MASK_EMPHASIZE_RED
                | MASK_EMPHASIZE_BLUE,
        );

        let pixel =
            CompositedPixel {
                source:
                    PixelSource::Backdrop,
                palette_address:
                    0x3F11,
            };

        let mut read_address =
            None;

        let frame_pixel =
            ppu.frame_pixel_from_composited(
                pixel,
                &mut |address| {
                    read_address =
                        Some(address);
                    0xE5
                },
            );

        assert_eq!(
            read_address,
            Some(0x3F11)
        );

        assert_eq!(
            frame_pixel.color_index(),
            0x20
        );

        // Red and blue emphasis bits become bits 0 and 2.
        assert_eq!(
            frame_pixel.emphasis(),
            0b101
        );
    }

    #[test]
    fn frame_pixel_from_composited_keeps_palette_color_without_grayscale() {
        let mut ppu =
            Ppu::new();

        let frame_pixel =
            ppu.frame_pixel_from_composited(
                CompositedPixel::default(),
                &mut |_| 0xE5,
            );

        assert_eq!(
            frame_pixel.color_index(),
            0x25
        );

        assert_eq!(
            frame_pixel.emphasis(),
            0
        );
    }

}
