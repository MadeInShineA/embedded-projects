#![deny(unsafe_code)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::digital::InputPin;
use microbit::{display::blocking::Display, hal::Timer, Board};
use panic_rtt_target as _;

const FRAME_MS: u32 = 100;

type LedDisplay = [[u8; 5]; 5];

const NOTHING_LED_MATRIX: LedDisplay = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];

const IDLE_LED_MATRIX: LedDisplay = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];

const LEFT_ARROW_LED_MATRIX: LedDisplay = [
    [0, 0, 1, 0, 0],
    [0, 1, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 1, 0, 0, 0],
    [0, 0, 1, 0, 0],
];

const RIGHT_ARROW_LED_MATRIX: LedDisplay = [
    [0, 0, 1, 0, 0],
    [0, 0, 0, 1, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 0, 1, 0],
    [0, 0, 1, 0, 0],
];

enum Blink {
    On,
    Off,
}

impl Blink {
    fn toggle(self) -> Self {
        match self {
            Blink::On => Blink::Off,
            Blink::Off => Blink::On,
        }
    }
}

#[entry]
fn main() -> ! {
    let board = Board::take().unwrap();

    let mut timer = Timer::new(board.TIMER1);
    let mut display = Display::new(board.display_pins);

    let mut a_button = board.buttons.button_a;
    let mut b_button = board.buttons.button_b;

    let mut blink_state = Blink::On;

    loop {
        let a_is_pressed = a_button.is_low().unwrap();
        let b_is_pressed = b_button.is_low().unwrap();

        let arrow = match (a_is_pressed, b_is_pressed) {
            (true, false) => Some(LEFT_ARROW_LED_MATRIX),
            (false, true) => Some(RIGHT_ARROW_LED_MATRIX),
            _ => None,
        };

        let frame = match arrow {
            Some(arrow) => {
                let frame = match blink_state {
                    Blink::On => arrow,
                    Blink::Off => NOTHING_LED_MATRIX,
                };
                blink_state = blink_state.toggle();
                frame
            }
            None => {
                blink_state = Blink::On;
                IDLE_LED_MATRIX
            }
        };

        display.show(&mut timer, frame, FRAME_MS);
    }
}
