use embedded_hal::delay::DelayNs;
use microbit::{hal::Timer, pac::TIMER0};
use ten80av_rs::{devices::external::AnalogDeviceController, utils::serial::Serial};

use crate::compass::{HIGH_APPROXIMATION,MID_APPROXIMATION,LOW_APPROXIMATION};
use core::fmt::Write;

#[derive(PartialEq)]
/// whats the last color the sensor has seen
enum RecentColor {
    BLACK,
    WHITE
}

pub struct NeighborhoodChallenge;



impl NeighborhoodChallenge {



    pub fn neighborhood_challenge<L: microbit::hal::saadc::Channel,R: microbit::hal::saadc::Channel>(
        pwm_value:u16,
        compensation:crate::compass::CompassTurningValueCompensation,
        timer:&mut Timer<TIMER0>,
        serial: &mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController,
        left_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<L>,
        right_ir_sensor: &mut ten80av_rs::devices::external::IRSensor<R>,
        analog_controller:&mut AnalogDeviceController,
    ) {

        turning_motor.reset_direction(servo_motor_controller);
        acceleration_motor.change_state(servo_motor_controller, ten80av_rs::devices::external::MotorState::Forward);
        acceleration_motor.change_speed(servo_motor_controller, pwm_value);
        // check for the enable line (left and right on)
        // then

            // check for clock (black line on the left IR sensor)
            // if the clock is seen (also known as black on the left ir) 
            // check the right one

            // if the right IR sensor sees black, record that 
            // and start looking for the next white spot on the left sensor

            // then use the compiled information to decide which way to turn



        // what are the last two things the clock has seen
        let mut instruction_cache:[Option<bool>;2] = [None,None];
        /// 0 = index 0
        /// 1 = index 1 
        /// 3 = dump
        let mut instruction_cache_ptr = 3_usize;


        // assume the most recent color is white because why wouldnt it be
        // useful to prevent a left (1,1) input from being read just 
        // because you went over one long black streak 
        let mut recent_left_ir_color = RecentColor::WHITE;

        // this is just here to prevent nesting/misc functions
        let mut check_right = false;

        // maybe dump the first instruction it sees?



        loop {
            // update the most recently seen color
            {
                let left_value = left_ir_sensor.measure(analog_controller);
                let left_detected_black = left_value > 0;
                
                // make sure you're not double reading black 
                if left_detected_black && recent_left_ir_color != RecentColor::BLACK {
                    Serial::write_info(serial, "detected_black left. setting check right");
                    check_right = true;
                }

                // update the recent color thingy
                if left_detected_black {
                    // Serial::write_info(serial, "updating left_detected_black to black");
                    recent_left_ir_color = RecentColor::BLACK;
                }
                else {
                    // Serial::write_info(serial, "updating left_detected_black to white");
                    recent_left_ir_color = RecentColor::WHITE;
                }
            }


            // if left has detected black and you're not double reading
            if check_right {
                // check for BLACKS timer

                check_right = false;
                let mut check_for_blacks = 0;
                write!(serial,"ptr position: {instruction_cache_ptr:?}\r\n");
                let mut right_detected_black= false;
                // check for black for 250 miliseconds
                while check_for_blacks != 250 {
                    
                    // Serial::write_info(serial, "checking right sensor");
                    let right_value = right_ir_sensor.measure(analog_controller);
                    let right_detected_black_t = right_value > 0;
                    if right_detected_black_t {
                        right_detected_black = true;
                    }
                    timer.delay_ms(1);
                    check_for_blacks += 1;
                }
                write!(serial, "value read from right sensor: ({right_detected_black:?}) \r\n");

                

                // wait the left detector already protects against double reads
                // why does the right ir have to do the same?
                // if right_detected_black {
                //     recent_right_ir_color = RecentColor::BLACK;
                // }
                // else {
                //     recent_right_ir_color = RecentColor::WHITE;
                // }
                
                if instruction_cache_ptr != 3 {
                    if right_detected_black {
                        
                        instruction_cache[instruction_cache_ptr] = Some(true);
                    }
                    else {
                        instruction_cache[instruction_cache_ptr] = Some(false);
                    }
                }
                else {
                    // do nothing because we are ignoring the command if we set the ptr to 0 here it would get set to 1 in line 121
                }

                write!(serial, "{instruction_cache:?}\r\n");


                instruction_cache_ptr = match instruction_cache_ptr {
                    0 => 1,
                    1 => {
                        // flush the cache then set the value to 0
                        write!(serial, "{instruction_cache:?}\r\n");
                        Serial::write_info(serial, "flushing cache");

                        NeighborhoodChallenge::flush_instruction_cache(instruction_cache, serial, timer, turning_motor, acceleration_motor, servo_motor_controller);
                        // because we flushed the instruction cache we're going to set the next line to dump
                        3
                    },
                    3 => {
                        // if we dumped the last command, consider the next

                        0
                    }
                    _ => {
                        panic!("que")
                    }
                }

                
            }


            timer.delay_ms(50);
        }


    }


    /// clear the cache and do an action based on the items inside of the cache
    fn flush_instruction_cache(
        mut cache: [Option<bool>;2],
        serial: &mut ten80av_rs::utils::serial::UartePort<microbit::pac::UARTE0>,
        timer:&mut Timer<TIMER0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController
    ) {

        if let (Some(first_seen_value),Some(last_seen_value)) = (cache[0],cache[1]) {
            // let last_seen_value = x;

            // if the last value is set then the first value should be set
            // let first_seen_value = cache[0].unwrap();

            // remember, true = 1 false = 0
            if !first_seen_value && !last_seen_value {
                // 0,0
                NeighborhoodChallenge::stop(timer, turning_motor, acceleration_motor, servo_motor_controller);
            }
            else if !first_seen_value && last_seen_value {
                // 0,1
                NeighborhoodChallenge::forward(timer, turning_motor, acceleration_motor, servo_motor_controller);
            }
            else if first_seen_value && !last_seen_value {
                // 1,0
                NeighborhoodChallenge::right(timer, turning_motor, acceleration_motor, servo_motor_controller);
            }
            else if first_seen_value && last_seen_value {
                // 1,1
                NeighborhoodChallenge::left(timer, turning_motor, acceleration_motor, servo_motor_controller);
            }
            else {
                panic!("que")
            }

            // clean cache
            cache[0] = None;
            cache[1] = None;
            
        }
        else {
            Serial::write(serial, "Cannot flush partially empty instruction cache. Aborting", ten80av_rs::utils::serial::MessageSeverity::Error);
            panic!("")
        }
    }

    pub fn right(
        timer:&mut Timer<TIMER0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController
    ) {
        timer.delay_ms(1500);
        turning_motor.raw_change_servo_angle(servo_motor_controller, 350);
        timer.delay_ms(3700);
        turning_motor.reset_direction(servo_motor_controller);
    }
    
    pub fn left(
        timer:&mut Timer<TIMER0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController
    ) {
        timer.delay_ms(1500);
        turning_motor.raw_change_servo_angle(servo_motor_controller, 530);
        timer.delay_ms(3700);
        turning_motor.reset_direction(servo_motor_controller);
    }

    pub fn forward(
        timer:&mut Timer<TIMER0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController
    ) {

        // turning_motor.raw_change_servo_angle(servo_motor_controller, 450);
        acceleration_motor.forward(servo_motor_controller);
        timer.delay_ms(1000);
        turning_motor.reset_direction(servo_motor_controller);

    }


    pub fn stop(
        timer:&mut Timer<TIMER0>,
        turning_motor: &mut ten80av_rs::devices::external::TurningMotor,
        acceleration_motor:&mut ten80av_rs::devices::external::AccelerationMotor,
        servo_motor_controller: &mut ten80av_rs::devices::external::ServoMotorController
    ) {
        acceleration_motor.brake(servo_motor_controller);
        turning_motor.reset_direction(servo_motor_controller);

    }


}