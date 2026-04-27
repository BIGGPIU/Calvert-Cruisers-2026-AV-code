use embedded_hal::delay::DelayNs;
use microbit::{hal::Timer, pac::{TIMER0, nfct::rxd::amount}};
use ten80av_rs::utils::serial::Serial;
use core::fmt::Write;

pub const SEC_5_APPROX:f64 = 0.0;

pub const HIGH_APPROXIMATION:f64 = 45.33;
pub const MID_APPROXIMATION:f64 = 15.56;
pub const LOW_APPROXIMATION:f64 = 15.11;

/// The tests gave three minorly different turning velocities for each amount of time, this enum allows you to choose which value you want to use
pub enum CompassTurningValueCompensation {
    
    /// Got from tests that ran for 1s. 
    /// Might overshoot
    HIGH,
    /// Got from test that ran for 2s. 
    /// Might undershoot
    MID,
    /// Got from tests that ran for 0.5s. 
    /// Might undershoot
    LOW
}

// M2 U2 M2 U2 M U2 M2 U2 M U M2 U' M2

pub struct Compass;


impl Compass {



    /// Negative degrees dont exist in real life
    /// 
    /// ok im gonna assume you're not retarded and know how to convert a negative angle to a positive one 
    /// 
    /// ex: if the challenge asks you to go to 90 deg you would put 270 deg as the desired degrees
    pub fn compass_challenge_0deg_aligned(
        desired_degrees:u16,
        starting_degrees:u16,
        pwm_value:u16,
        compensation:CompassTurningValueCompensation,
        timer:&mut Timer<TIMER0>,
        serial: &mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
    ) {
        // in ms 
        let amount_of_time_to_move;
        
        

        match compensation {
            CompassTurningValueCompensation::HIGH => {
                // (desired degrees - starting degrees)/velocity
            
                amount_of_time_to_move = ((desired_degrees as f64 / HIGH_APPROXIMATION) * 1000.0) as u32;
            },
            CompassTurningValueCompensation::MID => {
                amount_of_time_to_move = ((desired_degrees as f64 / MID_APPROXIMATION) * 1000.0) as u32;
            },
            CompassTurningValueCompensation::LOW => {
                amount_of_time_to_move = ((desired_degrees as f64 / LOW_APPROXIMATION) * 1000.0) as u32;;
            },
        }

        
        write!(serial, "amount of time to move: {:?} \r\n",amount_of_time_to_move);

        // it was in seconds before so we're moving it to miliseconds
        

        turning_motor.reset_direction(servo_motor_controller);
        acceleration_motor.brake(servo_motor_controller);
        
        timer.delay_ms(1500);

        turning_motor.raw_change_servo_angle(servo_motor_controller, 150);
        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
        acceleration_motor.forward(servo_motor_controller);

        timer.delay_ms(amount_of_time_to_move);

        acceleration_motor.brake(servo_motor_controller);
    }

    /// Negative degrees dont exist in real life
    pub fn compass_challenge(
        desired_degrees:u16,
        starting_degrees:u16,
        pwm_value:u16,
        compensation:CompassTurningValueCompensation,
        timer:&mut Timer<TIMER0>,
        serial: &mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,


    ) {

        Serial::write_info(serial, "Starting compass challenge.");

        let mut real_desired_degrees = desired_degrees;
        let mut real_starting_degrees = starting_degrees;
        let mut amount_of_time_to_move:u32;

        // lets say we are at 90 deg and we're trying to reach 240 degrees
        // since we can only turn left we would reach 240 degrees by 
        // saying we start at 90+360 and then just reaching 240 from

        // if we cannot turn left to get to our degrees within one circle 
        // then we just do two circles
        // #winning #sosmart #200iq
        if starting_degrees > real_desired_degrees {
           real_starting_degrees += 360; 
        }
        

        
        match compensation {
            CompassTurningValueCompensation::HIGH => {
                // (desired degrees - starting degrees)/velocity
                amount_of_time_to_move = (((real_starting_degrees - real_desired_degrees) as f64 / HIGH_APPROXIMATION) * 1000.0) as u32;
            },
            CompassTurningValueCompensation::MID => {
                amount_of_time_to_move = (((real_starting_degrees - real_desired_degrees) as f64 / MID_APPROXIMATION) * 1000.0) as u32;
            },
            CompassTurningValueCompensation::LOW => {
                amount_of_time_to_move = (((real_starting_degrees - real_desired_degrees) as f64 / LOW_APPROXIMATION) * 1000.0) as u32;
            },
        }

        write!(serial, "amount of time to move: {:?} ",amount_of_time_to_move);

        // it was in seconds before so we're moving it to miliseconds
        

        turning_motor.reset_direction(servo_motor_controller);
        acceleration_motor.brake(servo_motor_controller);
        
        timer.delay_ms(1500);

        turning_motor.raw_change_servo_angle(servo_motor_controller, 600);
        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
        acceleration_motor.forward(servo_motor_controller);

        timer.delay_ms(amount_of_time_to_move);

        acceleration_motor.brake(servo_motor_controller);


    }
}