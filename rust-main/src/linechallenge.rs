use embedded_hal::delay::DelayNs;
use microbit::{hal::Timer, pac::TIMER0};
use ten80av_rs::{devices::external::AnalogDeviceController, utils::serial::Serial};

use core::fmt::Write;

/// Use this to get the values of the types of turns
enum TurnTypes {
    Straight,
    MinorLeft,
    MajorLeft,
    MinorRight,
    MajorRight,
}


impl TurnTypes {
    pub fn value(self) -> u16 {
        return match self {
            TurnTypes::Straight => 450,
            TurnTypes::MinorLeft => 530,
            TurnTypes::MajorLeft => 530,
            TurnTypes::MinorRight => 350,
            TurnTypes::MajorRight => 350,
        }
    }
}



pub struct LineChallenge;

/// how long is too long to see black in miliseconds
const YOUSEENBLACKFORTOOLONGGNG:u32 = 200;


impl LineChallenge {




    pub fn line_challenge_v1<L: microbit::hal::saadc::Channel,R: microbit::hal::saadc::Channel >(
        pwm_value:u16,
        timer:&mut Timer<TIMER0>,
        serial:&mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        acceleration_motor: &mut ten80av_rs::devices::external::AccelerationMotor,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
        analog_controller:&mut AnalogDeviceController,
        left_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<L>,
        right_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<R>
    ) {

        // turn the motor on
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);
        acceleration_motor.change_speed(servo_motor_controller, pwm_value);

        // how much time in ms has the left sensor read a black input
        let mut left_detected_ms = 0_u32;
        
        // how much time in ms has the right sensor read a black input
        let mut right_detected_ms = 0_u32;

        loop {
            let measured_value_left = left_ir_sensor.measure(analog_controller);
            let measured_value_right = right_ir_sensor.measure(analog_controller);

            let left_detected_black = measured_value_left > 0;
            let right_detected_black = measured_value_right > 0;

            // if both are detected
            if left_detected_black && right_detected_black {
                Serial::write(serial, "both left and right IR sensors read black. Aborting", ten80av_rs::utils::serial::MessageSeverity::Error);
                acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Brake);
                turning_motor.reset_direction(servo_motor_controller);
                panic!()
            }
            else if left_detected_black {
                Serial::write_info(serial, "Left detected black");
                write!(serial,"{measured_value_left:?}\r\n").unwrap();
                right_detected_ms = 0;
                left_detected_ms += 1;
                // turn right
                if left_detected_ms > YOUSEENBLACKFORTOOLONGGNG || true {
                    Serial::write_info(serial, "Major Turn");
                    // major right turn
                    turning_motor.raw_change_servo_angle(servo_motor_controller, TurnTypes::MajorRight.value());
                }
                else {
                    Serial::write_info(serial, "Minor Turn");
                    // minor right turn
                    turning_motor.raw_change_servo_angle(servo_motor_controller, TurnTypes::MinorRight.value());
                }
                
            }
            else if right_detected_black {
                Serial::write_info(serial, "Right detected black");
                write!(serial,"{measured_value_right:?}\r\n").unwrap();
                left_detected_ms = 0;
                right_detected_ms += 1;

                // turn left
                if right_detected_ms > YOUSEENBLACKFORTOOLONGGNG || true {
                    Serial::write_info(serial, "Major Turn");
                    turning_motor.raw_change_servo_angle(servo_motor_controller, TurnTypes::MajorLeft.value());
                }
                else {
                    Serial::write_info(serial, "Minor Turn");
                    turning_motor.raw_change_servo_angle(servo_motor_controller, TurnTypes::MinorLeft.value());
                }
            }
            else {
                left_detected_ms = 0;
                right_detected_ms = 0;
                turning_motor.raw_change_servo_angle(servo_motor_controller, TurnTypes::Straight.value());
            }
            

            timer.delay_ms(1);
        }


        
    }

    pub fn line_challenge_v2<L: microbit::hal::saadc::Channel,R: microbit::hal::saadc::Channel >(
        pwm_value:u16,
        timer:&mut Timer<TIMER0>,
        serial:&mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        acceleration_motor: &mut ten80av_rs::devices::external::AccelerationMotor,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
        analog_controller:&mut AnalogDeviceController,
        left_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<L>,
        right_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<R>
    ) {

        // turn the motor on
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);
        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
    
        // amount of ms its detected a line for
        let mut anger_threshhold_ms = 0_u32;
        let mut is_left:Option<bool> = None;

        loop {
            let measured_value_left = left_ir_sensor.measure(analog_controller);
            let measured_value_right = right_ir_sensor.measure(analog_controller);


            if measured_value_left > 0 && measured_value_right > 0 {
                Serial::write(serial, "you picked up the robot. Aborting", ten80av_rs::utils::serial::MessageSeverity::Error);
            }

            if measured_value_left > 0 {
                is_left = Some(true);
                anger_threshhold_ms += 1;
            }
            else if measured_value_right > 0 {
                is_left = Some(false);
                anger_threshhold_ms += 1;
            }
            else {
                anger_threshhold_ms = 0;
            }

            if anger_threshhold_ms >= 100 {
                if let Some(go_left) = is_left {
                    if go_left {
                        turning_motor.raw_change_servo_angle(servo_motor_controller, 150);
                        timer.delay_ms(250);
                    }
                    else {
                        turning_motor.raw_change_servo_angle(servo_motor_controller, 450);
                        timer.delay_ms(250);
                    }
                    turning_motor.reset_direction(servo_motor_controller);
                    anger_threshhold_ms = 0;
                }
            }
            
        }
    }


    pub fn line_challenge_v3<L: microbit::hal::saadc::Channel,R: microbit::hal::saadc::Channel >(
        pwm_value:u16,
        timer:&mut Timer<TIMER0>,
        serial:&mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        acceleration_motor: &mut ten80av_rs::devices::external::AccelerationMotor,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
        analog_controller:&mut AnalogDeviceController,
        left_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<L>,
        right_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<R>
    ) {
        let mut go_left = false;

        // turn the motor on
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);
        acceleration_motor.change_speed(servo_motor_controller, pwm_value);


        loop {

            let right_ir_sensor_see_black = right_ir_sensor.measure(analog_controller) > 0;
            let left_ir_sensor_see_black = left_ir_sensor.measure(analog_controller) > 0 ;

            if left_ir_sensor_see_black && right_ir_sensor_see_black {
                // Serial::write_info(serial, "Reached end of challenge. Aborting");
                
                // acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Brake);
                // turning_motor.reset_direction(servo_motor_controller);
                // break;
                Serial::write_info(serial, "The Robot is confused. Doing nothing until next check");
                continue;
            }

            if go_left {
                turning_motor.raw_change_servo_angle(servo_motor_controller, TurnTypes::MajorLeft.value());
                
                if left_ir_sensor_see_black {
                    go_left = !go_left;
                }
            }
            if !go_left {
                turning_motor.raw_change_servo_angle(servo_motor_controller, TurnTypes::MajorRight.value());

                if right_ir_sensor_see_black {
                    go_left = !go_left;
                }
            }

            timer.delay_ms(1);
        }


    }
}