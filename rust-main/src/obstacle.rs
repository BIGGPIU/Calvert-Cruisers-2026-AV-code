use embedded_hal::delay::DelayNs;
use microbit::{hal::Timer, pac::TIMER0};
use ten80av_rs::{devices::external::AnalogDeviceController, utils::serial::Serial};

use core::fmt::Write;

pub struct Obstacle;

const TSTOOCLOSEGNG:u32 = 70;

impl Obstacle {

    pub fn avoid_obstacle_double(
        pwm_value:u16,
        timer:&mut Timer<TIMER0>,
        serial:&mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        turning_motor:&mut ten80av_rs::devices::external::TurningMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
        distance_sensor: &mut ten80av_rs::devices::external::UltraSonicDistanceSensor
    ) {
        Serial::write(serial, "Starting Obstacle Challenge", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);

        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);

        

        // try to detect the object
        loop {
            let distance_value = match distance_sensor.measure_raw(timer) {
                Ok(x) => x,
                Err(e) => {
                    match e {
                        ten80av_rs::devices::external::UltrasonicDistanceSensorError::Timeout => {
                            continue;
                        },
                        ten80av_rs::devices::external::UltrasonicDistanceSensorError::Unknown(_) => {
                            Serial::write(serial, "Ultrasonic Distance Sensor Unkown Error. Aborting program", ten80av_rs::utils::serial::MessageSeverity::Error);
                            panic!()
                        },
                    }
                },
            };

            write!(serial,"distance: {distance_value:?}\r\n").unwrap();
            

            if TSTOOCLOSEGNG >= distance_value {
                Serial::write(serial, "Found object", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);
                break;
            }
            
            timer.delay_ms(1);
        }

        // avoid the object

        // turn right for 2 seconds
        turning_motor.raw_change_servo_angle(servo_motor_controller, 350);
        
        timer.delay_ms(1500);

        // turn left for 2 seconds
        turning_motor.raw_change_servo_angle(servo_motor_controller, 530);

        timer.delay_ms(3500);

        // calibrate until its aligned OR start treating this like an inbetween the lines challenge

        turning_motor.raw_change_servo_angle(servo_motor_controller, 350);

        timer.delay_ms(1050);

        turning_motor.reset_direction(servo_motor_controller);

        timer.delay_ms(500);
        
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Brake);

        Serial::write(serial, "Starting Obstacle Challenge", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);

        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);

        

        // try to detect the object
        loop {
            let distance_value = match distance_sensor.measure_raw(timer) {
                Ok(x) => x,
                Err(e) => {
                    match e {
                        ten80av_rs::devices::external::UltrasonicDistanceSensorError::Timeout => {
                            continue;
                        },
                        ten80av_rs::devices::external::UltrasonicDistanceSensorError::Unknown(_) => {
                            Serial::write(serial, "Ultrasonic Distance Sensor Unkown Error. Aborting program", ten80av_rs::utils::serial::MessageSeverity::Error);
                            panic!()
                        },
                    }
                },
            };

            write!(serial,"distance: {distance_value:?}\r\n").unwrap();
            

            if TSTOOCLOSEGNG >= distance_value {
                Serial::write(serial, "Found object", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);
                break;
            }
            
            timer.delay_ms(1);
        }

        // avoid the object

        // turn right for 2 seconds
        turning_motor.raw_change_servo_angle(servo_motor_controller, 350);
        
        timer.delay_ms(1500);

        // turn left for 2 seconds
        turning_motor.raw_change_servo_angle(servo_motor_controller, 530);

        timer.delay_ms(3500);

        // calibrate until its aligned OR start treating this like an inbetween the lines challenge

        turning_motor.raw_change_servo_angle(servo_motor_controller, 350);

        timer.delay_ms(1250);

        turning_motor.reset_direction(servo_motor_controller);

        timer.delay_ms(500);
        
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Brake);

    }

    pub fn avoid_obstacle(
        pwm_value:u16,
        timer:&mut Timer<TIMER0>,
        serial:&mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        turning_motor:&mut ten80av_rs::devices::external::TurningMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
        distance_sensor: &mut ten80av_rs::devices::external::UltraSonicDistanceSensor
    ) {
        Serial::write(serial, "Starting Obstacle Challenge", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);

        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);

        

        // try to detect the object
        loop {
            let distance_value = match distance_sensor.measure_raw(timer) {
                Ok(x) => x,
                Err(e) => {
                    match e {
                        ten80av_rs::devices::external::UltrasonicDistanceSensorError::Timeout => {
                            continue;
                        },
                        ten80av_rs::devices::external::UltrasonicDistanceSensorError::Unknown(_) => {
                            Serial::write(serial, "Ultrasonic Distance Sensor Unkown Error. Aborting program", ten80av_rs::utils::serial::MessageSeverity::Error);
                            panic!()
                        },
                    }
                },
            };

            write!(serial,"distance: {distance_value:?}\r\n").unwrap();
            

            if TSTOOCLOSEGNG >= distance_value {
                Serial::write(serial, "Found object", ten80av_rs::utils::serial::MessageSeverity::INFORMATIVE);
                break;
            }
            
            timer.delay_ms(1);
        }

        // avoid the object

        // turn right for 2 seconds
        turning_motor.raw_change_servo_angle(servo_motor_controller, 350);
        
        timer.delay_ms(1500);

        // turn left for 2 seconds
        turning_motor.raw_change_servo_angle(servo_motor_controller, 530);

        timer.delay_ms(3500);

        // calibrate until its aligned OR start treating this like an inbetween the lines challenge

        turning_motor.raw_change_servo_angle(servo_motor_controller, 350);

        timer.delay_ms(1050);

        turning_motor.reset_direction(servo_motor_controller);

        timer.delay_ms(500);
        
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Brake);

    }


}