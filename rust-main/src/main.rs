#![no_std]
#![no_main]

mod distance;
mod obstacle;
// normal file name
mod speakerfuncs;
mod linechallenge;
mod compass;
mod neighborhood;



use embedded_hal::delay::DelayNs;
use microbit::hal::saadc::SaadcConfig;
use microbit::hal::{ Clocks, Saadc, Timer, uarte};

use microbit::{self as _};
use microbit::{
    board::Board,
    display::blocking::Display
};
use ten80av_rs::devices::external::{AnalogDeviceController, IRSensor, UltraSonicDistanceSensor, UltrasonicDistanceSensorError};
use ten80av_rs::devices::internal::Speaker;
use ten80av_rs::utils::serial::Serial;


use core::fmt::Write;

use crate::compass::Compass;
use crate::distance::Distance;
use crate::linechallenge::LineChallenge;
use crate::obstacle::Obstacle;
use crate::speakerfuncs::MarisaTouhou;


#[cortex_m_rt::entry]
fn main_fn_board_implementation_new() -> ! {
    // get the stuff we need from the board
    let mut board = Board::take().unwrap();
    let mut display = Display::new(board.display_pins);
    let mut timer = Timer::new(board.TIMER0);



    // set up the ADC
    let saadc_config = SaadcConfig::default();
    let mut saadc = Saadc::new(board.ADC, saadc_config);

    
    // get the i2c pins
    let i2c_internal:microbit::hal::twim::Pins = board.i2c_internal.into();
    let i2c_external:microbit::hal::twim::Pins = board.i2c_external.into();

    // set up the serial writer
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

    // clear the serial monitor
    ten80av_rs::utils::serial::Serial::clear_terminal(&mut serial);

    let trigger_pin = board.edge.e16.into_push_pull_output(microbit::hal::gpio::Level::Low).degrade();
    let echo_pin = board.edge.e12.into_pullup_input().degrade();

    let mut uds = UltraSonicDistanceSensor::new(echo_pin, trigger_pin, 10_000, &mut serial);

    // uncomment me for the stay in your lane challenge
    // let mut right_ir_sensor = IRSensor::new(board.edge.e01.into_floating_input(), 16100, &mut serial);
    let mut right_ir_sensor = IRSensor::new(board.edge.e01.into_floating_input(), 16100, &mut serial);
    let mut left_ir_sensor = IRSensor::new(board.edge.e00.into_floating_input(), 16100, &mut serial);

    let mut analog_device_controller = AnalogDeviceController::new(saadc, &mut serial);
    

    // declare our controllers before initializing them with data
    let mut servo_controller = ten80av_rs::devices::external::ServoMotorController::new(board.TWIM0, i2c_external, &mut serial);

    // get our turning motor
    // min value: 350
    // max at 530
    // Neutral at 450
    let mut turning_motor = ten80av_rs::devices::external::TurningMotor::new(ten80av_rs::utils::ports::MicrotbitDriverPorts::S1,450).unwrap();
    let mut acceleration_motor = ten80av_rs::devices::external::AccelerationMotor::new(ten80av_rs::utils::ports::MicrotbitDriverPorts::M1).unwrap();

    turning_motor.reset_direction(&mut servo_controller);

    
    LineChallenge::line_challenge_v3(4095/4, &mut timer, &mut serial, &mut acceleration_motor, &mut turning_motor, &mut servo_controller, &mut analog_device_controller, &mut left_ir_sensor, &mut right_ir_sensor);

    // neighborhood::NeighborhoodChallenge::neighborhood_challenge(4095/4, compass::CompassTurningValueCompensation::HIGH, &mut timer, &mut serial, &mut turning_motor, &mut acceleration_motor, &mut servo_controller, &mut left_ir_sensor,&mut right_ir_sensor, &mut analog_device_controller);

    loop {
        let left = left_ir_sensor.measure_no_offset(&mut analog_device_controller);
        let right = right_ir_sensor.measure_no_offset(&mut analog_device_controller);

        write!(&mut serial, "left value: {left:?}\r\n");
        write!(&mut serial, "right value: {right:?}\r\n");

        let lefto = left_ir_sensor.measure(&mut analog_device_controller);
        let righto = right_ir_sensor.measure(&mut analog_device_controller);

        write!(&mut serial, "left value offset: {lefto:?}\r\n");
        write!(&mut serial, "right value offset: {righto:?}\r\n");

        

        timer.delay_ms(500);    
    }       

    // turning_motor.reset_direction(&mut servo_controller);

    // Compass::compass_challenge_0deg_aligned(126, 180, 4095, compass::CompassTurningValueCompensation::HIGH, &mut timer, &mut serial, &mut turning_motor, &mut acceleration_motor, &mut servo_controller);


    // let echo_pin = board.edge.e00.into_push_pull_output(microbit::hal::gpio::Level::Low).degrade();
    // let trigger_pin = board.edge.e16.into_pullup_input().degrade();

    // Serial::write_info(&mut serial, "Beginning compass challenge in 5 seconds");
    // turning_motor.raw_change_servo_angle(&mut servo_controller, 150);
    // timer.delay_ms(2000);


    // acceleration_motor.change_state(&mut servo_controller, ten80av_rs::devices::external::MotorState::Forward);

    // acceleration_motor.change_speed(&mut servo_controller, 4000);

    

    // timer.delay_ms(25000);

    // acceleration_motor.brake(&mut servo_controller);
    // acceleration_motor.change_speed(&mut servo_controller, 0);
    // turning_motor.reset_direction(&mut servo_controller);
    // Serial::write_info(&mut serial, "Completed compass challenge");

    // timer.delay_ms(5_000);



    // turning_motor.raw_change_servo_angle(&mut servo_controller, 200);

    // MarisaTouhou::stereo_murder(&mut board_speaker, &mut timer, &mut serial);

    // 30s
    // let max_time = 30_000_u16;
    // let mut elapsed = 0;
    // let mut switch = false;
    // let mut pwm_val = 350;


    // loop {
    //     pwm_val += 10;

    //     turning_motor.raw_change_servo_angle(&mut servo_controller, pwm_val);
    //     write!(serial,"pwm value: {pwm_val:?}\r\n");

    //     timer.delay_ms(1000);
    // }   

}

// https://alelouis.eu/blog/pwm-microbit/
// refernece to control servos

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    
    
    loop {

    }
}

// target thumbv7em-none-eabihf
