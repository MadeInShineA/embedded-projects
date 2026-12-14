#![deny(unsafe_code)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::digital::InputPin;
use microbit::{display::blocking::Display, hal::Timer, Board};
use panic_rtt_target as _;

const LED_DURATION: u32 = 100;
const NOTHING_DURATION: u32 = 100;

const NOTHING_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];

const IDLE_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];

const LEFT_ARROW_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 1, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 1, 0, 0, 0],
    [0, 0, 1, 0, 0],
];

const RIGHT_ARROW_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 0, 0, 1, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 0, 1, 0],
    [0, 0, 1, 0, 0],
];

#[derive(Debug)]
enum State {
    Idle,
    AJustPressed,
    ABlinkingStart,
    ABlinkingEnd,
    BJustPressed,
    BBlinkingStart,
    BBlinkingEnd,
}

#[entry]
fn main() -> ! {
    let board = Board::take().unwrap();

    let mut timer = Timer::new(board.TIMER1);
    let mut display = Display::new(board.display_pins);

    let mut a_button = board.buttons.button_a;
    let mut b_button = board.buttons.button_b;

    let mut current_state = State::Idle;

    loop {
        let a_is_pressed = a_button.is_low().unwrap();
        let b_is_pressed = b_button.is_low().unwrap();

        display.clear();

        match (a_is_pressed, b_is_pressed, &current_state) {
            (true, false, State::Idle) => {
                display.show(&mut timer, LEFT_ARROW_LED_MATRIX, LED_DURATION);
                current_state = State::AJustPressed;
            }
            (true, false, State::AJustPressed) => {
                current_state = State::ABlinkingStart;
            }
            (true, false, State::ABlinkingStart) => {
                display.show(&mut timer, NOTHING_LED_MATRIX, NOTHING_DURATION);
                current_state = State::ABlinkingEnd;
            }
            (false, true, State::Idle) => {
                display.show(&mut timer, RIGHT_ARROW_LED_MATRIX, LED_DURATION);
                current_state = State::BJustPressed;
            }
            (false, true, State::BJustPressed) => {
                current_state = State::BBlinkingStart;
            }
            (false, true, State::BBlinkingStart) => {
                display.show(&mut timer, NOTHING_LED_MATRIX, NOTHING_DURATION);
                current_state = State::BBlinkingEnd;
            }
            (false, false, _) => {
                display.show(&mut timer, IDLE_LED_MATRIX, LED_DURATION);
                current_state = State::Idle
            }
            (_, _, State::ABlinkingEnd) => {
                display.show(&mut timer, LEFT_ARROW_LED_MATRIX, LED_DURATION);
                current_state = State::ABlinkingStart;
            }
            (_, _, State::BBlinkingEnd) => {
                display.show(&mut timer, RIGHT_ARROW_LED_MATRIX, LED_DURATION);
                current_state = State::BBlinkingStart;
            }
            _ => {
                display.show(&mut timer, IDLE_LED_MATRIX, LED_DURATION);
                current_state = State::Idle
            }
        }
    }
}
