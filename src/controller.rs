#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
)]
pub enum NesButton {
    A,
    B,
    Select,
    Start,
    Up,
    Down,
    Left,
    Right,
}

impl NesButton {
    fn mask(self) -> u8 {
        match self {
            Self::A =>
                1 << 0,

            Self::B =>
                1 << 1,

            Self::Select =>
                1 << 2,

            Self::Start =>
                1 << 3,

            Self::Up =>
                1 << 4,

            Self::Down =>
                1 << 5,

            Self::Left =>
                1 << 6,

            Self::Right =>
                1 << 7,
        }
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
pub struct ControllerState {
    bits: u8,
}

impl ControllerState {
    pub fn set(
        &mut self,
        button: NesButton,
        pressed: bool,
    ) {
        let mask =
            button.mask();

        if pressed {
            self.bits |=
                mask;
        } else {
            self.bits &=
                !mask;
        }
    }

    pub fn pressed(
        &self,
        button: NesButton,
    ) -> bool {
        self.bits
            & button.mask()
            != 0
    }

    pub fn bits(
        &self,
    ) -> u8 {
        self.bits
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
pub struct StandardController {
    // The physical button state right now.
    live_state:
        ControllerState,

    // The snapshot currently being read by the CPU.
    shift_register:
        u8,

    // Whether the controller is continuously reloading its state.
    strobe:
        bool,
}

impl StandardController {
    pub fn set_state(
        &mut self,
        state: ControllerState,
    ) {
        self.live_state =
            state;
    }

    pub fn set_button(
        &mut self,
        button: NesButton,
        pressed: bool,
    ) {
        self.live_state.set(
            button,
            pressed,
        );
    }

    pub fn write_strobe(
        &mut self,
        high: bool,
    ) {
        // It must latch the current state of the buttons when the strobe goes from high to low.
        let was_high =
            self.strobe;

        self.strobe =
            high;

        if was_high && !high {
            self.shift_register =
                self.live_state.bits();
        }
    }

    pub fn read(
        &mut self,
    ) -> u8 {
        if self.strobe {
            // "A" here means the first serial button bit. For a standard
            // NES controller it maps to the A button, rather than meaning
            // that an arbitrary button is currently pressed.
            return u8::from(
                self.live_state
                    .pressed(
                        NesButton::A,
                    ),
            );
        }

        let value =
            self.shift_register
                & 0x01;

        // After the eight button bits have been read, an authentic standard
        // NES controller keeps returning 1 on D0. OR-ing with 0x80 inserts
        // that trailing 1 at the top of the register, so it remains there
        // after all remaining shifts.
        self.shift_register =
            (self.shift_register >> 1)
                | 0x80;

        value
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_state_can_store_multiple_buttons() {
        let mut state =
            ControllerState::default();

        state.set(
            NesButton::A,
            true,
        );

        state.set(
            NesButton::Start,
            true,
        );

        state.set(
            NesButton::Right,
            true,
        );

        assert!(
            state.pressed(
                NesButton::A,
            )
        );

        assert!(
            state.pressed(
                NesButton::Start,
            )
        );

        assert!(
            state.pressed(
                NesButton::Right,
            )
        );

        assert_eq!(
            state.bits(),
            0b1000_1001
        );
    }

    #[test]
    fn controller_serial_read_sorted_a_b_select_start_udlr() {
        let mut controller =
            StandardController::default();

        for button in [
            NesButton::A,
            NesButton::Select,
            NesButton::Up,
            NesButton::Left,
        ] {
            controller.set_button(
                button,
                true,
            );
        }

        controller.write_strobe(
            true,
        );

        controller.write_strobe(
            false,
        );

        let report = [
            controller.read(),
            controller.read(),
            controller.read(),
            controller.read(),
            controller.read(),
            controller.read(),
            controller.read(),
            controller.read(),
        ];

        assert_eq!(
            report,
            [
                1, // A
                0, // B
                1, // Select
                0, // Start
                1, // Up
                0, // Down
                1, // Left
                0, // Right
            ]
        );
    }

    #[test]
    fn official_controller_responds_with_one_after_eight_bits() {
        let mut controller =
            StandardController::default();

        controller.write_strobe(
            true,
        );

        controller.write_strobe(
            false,
        );

        for _ in 0..8 {
            let _ =
                controller.read();
        }

        assert_eq!(
            controller.read(),
            1
        );

        assert_eq!(
            controller.read(),
            1
        );
    }

    #[test]
    fn high_strobe_always_reads_current_serial() {
        let mut controller =
            StandardController::default();

        controller.set_button(
            NesButton::A,
            true,
        );

        controller.write_strobe(
            true,
        );

        assert_eq!(
            controller.read(),
            1
        );

        assert_eq!(
            controller.read(),
            1
        );

        assert_eq!(
            controller.read(),
            1
        );

        controller.set_button(
            NesButton::A,
            false,
        );

        assert_eq!(
            controller.read(),
            0
        );
    }

    #[test]
    fn live_input_changes_does_not_change_latched_report() {
        let mut controller =
            StandardController::default();

        controller.set_button(
            NesButton::B,
            true,
        );

        controller.write_strobe(
            true,
        );

        controller.write_strobe(
            false,
        );

        // User releases B AFTER snapshot.
        controller.set_button(
            NesButton::B,
            false,
        );

        // A.
        assert_eq!(
            controller.read(),
            0
        );

        // B from old snapshot.
        assert_eq!(
            controller.read(),
            1
        );
    }


}
