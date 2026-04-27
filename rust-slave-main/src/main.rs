#![no_std]
#![no_main]

mod speakerfuncs;

// mod serial_writer;
// mod radio;
// mod art;
// mod speakerfuncs;
// use core::write;
// use embedded_hal::{delay::DelayNs, digital::InputPin};
// use microbit::{Board, display::blocking::Display, hal::{Clocks, Timer, uarte}};
use core::{fmt::Write, ptr::write_bytes};

// use crate::serial_writer::UartePort;

// #[cortex_m_rt::entry]
// fn main_fn_board_implementation() -> ! {
    
//     // take the board
//     let mut board = Board::take().unwrap();
//     let mut display = Display::new(board.display_pins);
//     let mut timer = Timer::new(board.TIMER0);

//     let mut clocks = Clocks::new(board.CLOCK).enable_ext_hfosc();

    
//     // set up the serial
//     let mut serial: serial_writer::UartePort<microbit::pac::UARTE0> = {
        
//         let uart_pins = board.uart;
        
//         let serial = uarte::Uarte::new(
//             board.UARTE0, 
//             uart_pins.into(), 
//             uarte::Parity::EXCLUDED, 
//             uarte::Baudrate::BAUD115200
//         );
        
//         UartePort::new(serial)
//     };
    
//     // test the serial
//     let _ = write!(serial,"\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\nHI PUTTY \r\n");
    
//     let mut radio = radio::Radio::new(board.RADIO, &clocks, microbit::hal::ieee802154::Channel::_20, 500_000, true,&mut serial);


//     let _ = write!(serial, "Started Ultrasonic Distance sensor \r\n");

//     let message = "hello world".as_bytes();

//     write!(serial,"starting loop\r\n").unwrap();
//     loop {
//         if board.buttons.button_a.is_low().unwrap() {

//             // display.show(&mut timer , art::ONE, 1000);
//             match radio.write(message, &mut timer) {
//                 Ok(x) => {
//                     display.show(&mut timer , art::CHECK, 1000);
//                 },
//                 Err(_) => {
//                     display.show(&mut timer , art::LED_F, 1000);
//                     write!(serial,"radio timeout. \r\n").unwrap();
//                 },
//             };
//         }

//         timer.delay_ms(100);
//     }

    
// }



// #[panic_handler]
// fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    
    
//     loop {

//     }
// }

use embedded_hal::delay::DelayNs;
use microbit::{Board, hal::{Clocks, Timer, ieee802154, uarte}};
use ten80av_rs::{devices::internal::{Speaker, radio::RecieverRadio}, utils::serial::Serial};

use crate::speakerfuncs::MarisaTouhou;

#[cortex_m_rt::entry]
fn main_fn() -> !{
    let mut board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);

    let mut clocks = Clocks::new(board.CLOCK).enable_ext_hfosc();

    let mut radio = RecieverRadio::new_nolog(board.RADIO, &clocks, ieee802154::Channel::_11, 100_000);
    
    radio.set_password([9,1,1]);

    let mut serial:ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0> = {
        
        let uart_pins: microbit::board::UartPins = board.uart;

        let serial = uarte::Uarte::new(
            board.UARTE0, 
            uart_pins.into(), 
            uarte::Parity::EXCLUDED, 
            uarte::Baudrate::BAUD115200
        );
        
        ten80av_rs::utils::serial::UartePort::new(serial)
    };

    // Serial::clear_terminal(&mut serial);

    let mut speaker = Speaker::new(board.speaker_pin.into_push_pull_output(microbit::hal::gpio::Level::Low).degrade());

    // MarisaTouhou::freedom_dive(&mut speaker, &mut timer, &mut serial);
    // MarisaTouhou::shanghai_alice_of_meiji_17(&mut speaker, &mut timer, &mut serial);
    MarisaTouhou::bad_apple(&mut speaker, &mut timer, &mut serial);

    loop {
        // let m = match radio.read(&mut timer, &mut serial) {
        //     Ok(x) => x,
        //     Err(e) => {
        //         match e {
        //             ten80av_rs::devices::internal::radio::RecieverError::Timeout => {
        //                 continue;
        //             },
        //             _ => {
        //                 panic!("bad len")
        //             }
        //         }
        //     },
        // };

        // for i in m {
        //     // write!(serial,i);
        // }
    }
}

// #[cortex_m_rt::entry]
// fn main_fn_test() -> ! {
//     let mut board = Board::take().unwrap();
//     let mut timer = Timer::new(board.TIMER0);

//     let mut serial:ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0> = {
        
//         let uart_pins: microbit::board::UartPins = board.uart;

//         let serial = uarte::Uarte::new(
//             board.UARTE0, 
//             uart_pins.into(), 
//             uarte::Parity::EXCLUDED, 
//             uarte::Baudrate::BAUD115200
//         );
        
//         ten80av_rs::utils::serial::UartePort::new(serial)
//     };

//     let message: [u8; 16] = [233,233,6,1,0,1,1,1,0,0,0,0,0,0,0,0];

//     loop {
//         for i in message {
            
//         }
//         timer.delay_ms(1000);
//     }
// }

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    
    
    loop {

    }
}