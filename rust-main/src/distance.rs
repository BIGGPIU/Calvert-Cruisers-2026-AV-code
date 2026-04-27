use embedded_hal::delay::DelayNs;
use microbit::{hal::Timer, pac::TIMER0};
use ten80av_rs::utils::serial::Serial;


use core::fmt::Write;

use microbit::{
    board::Board,
    display::blocking::Display
};

pub const VELOCITY:f64 = 0.2369;


pub enum Units {
    Meters(f64),
    Inches(f64),
    Centimeters(f64),
    Feet(f64)
}

impl Units {
    #[inline]
    pub fn convert_distance_to_meters(self) -> f64 {
        return match self{
            Units::Meters(x) => x,
            Units::Inches(x) => x/39.37,
            Units::Centimeters(x) => x*100_f64,
            Units::Feet(x) => x/3.281,
        };
    }
}


/// functions for the distance challenge
pub struct Distance {

}

impl Distance {

    /// main function for the distance challenge. Only works with the ten80av_rs library
    pub fn travel_distance(
    distance_to_travel:Units,
    pwm_value:u16,
    timer:&mut Timer<TIMER0>,
    serial:&mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
    acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
    turning_motor:&mut ten80av_rs::devices::external::TurningMotor,
    servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
    ) {

        Serial::write(serial, "Starting distance challenge", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);

        let distance_m = distance_to_travel.convert_distance_to_meters();

        Serial::write(serial, "translated Distance", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);

        // in miliseconds
        let time_to_accelerate:f64 = Distance::calculate_milis_to_accelerate_for(Units::Meters(distance_m));

        Serial::write(serial, "calculated time to accelerate", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);


        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
        turning_motor.reset_direction(servo_motor_controller);

        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);

        
        Serial::write(serial, "Starting to move to distance", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);
        
        write!(serial, "goal time: {:?}\r\n",time_to_accelerate).unwrap();
        
        let mut elapsed_miliseconds:f64 = 0_f64;

        while time_to_accelerate >= elapsed_miliseconds {
            elapsed_miliseconds+=1_f64;
            timer.delay_ms(1);
        }

        Serial::write(serial, "Successfully completed Distance challenge. Stopping.", ten80av_rs::utils::serial::MessageSeverity::OK);
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Brake);
    }

    #[inline]
    /// calculate how many miliseconds the vehicle should accelerate for.
    fn calculate_milis_to_accelerate_for(distance_meters:Units) -> f64 {
        return (distance_meters.convert_distance_to_meters() / VELOCITY) * 1000_f64;
    }



    pub fn distance_tests(
        pwm_value:u16,
        timer:&mut Timer<TIMER0>,
        display:&mut Display,
        serial:&mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        turning_motor:&mut ten80av_rs::devices::external::TurningMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController
    ) {
        let challenges = [
            Units::Feet(1.7), // 0.51816 meters
            // Units::Centimeters(42.3),
            // Units::Meters(0.8),
            Units::Inches(19.6), // 0.49784 meterd
            // Units::Feet(2.3),
            // Units::Centimeters(28.7),
            Units::Meters(0.5),
            Units::Inches(14.2),
            Units::Feet(0.9),
            // Units::Centimeters(51.4)
        ];
        let message = "abcdefghijklmnopqrstuvwxyz";


        for i in challenges {
            display.show(timer, ten80av_rs::utils::display::art::WARNING, 3000);
            ten80av_rs::utils::display::DisplayFuncs::display_message(message, display, timer, 10000);
            Distance::travel_distance(i, pwm_value, timer, serial, acceleration_motor, turning_motor, servo_motor_controller);
            display.show(timer, ten80av_rs::utils::display::art::CHECK, 10000);
        }   
    }
}