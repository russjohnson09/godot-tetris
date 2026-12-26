use std::env;
use std::error::Error;
use std::process;
use std::thread::sleep;
use std::time::Duration;

use gpio_cdev::{Chip, LineHandle, LineRequestFlags};

const GPIO_CHIP_PATH: &str = "/dev/gpiochip0";
const ENABLE_PULSE_TIME: Duration = Duration::from_micros(5);
const COMMAND_SETTLE_TIME: Duration = Duration::from_micros(60);
const CLEAR_DISPLAY_TIME: Duration = Duration::from_millis(2);

const DEFAULT_PINS: LcdPins = LcdPins {
    register_select: 4,
    enable: 17,
    data4: 22,
    data5: 23,
    data6: 24,
    data7: 25,
};

#[derive(Clone, Copy, Debug)]
struct LcdPins {
    register_select: u32,
    enable: u32,
    data4: u32,
    data5: u32,
    data6: u32,
    data7: u32,
}

impl LcdPins {
    fn as_list(self) -> [u32; 6] {
        [
            self.register_select,
            self.enable,
            self.data4,
            self.data5,
            self.data6,
            self.data7,
        ]
    }
}

struct Hd44780Lcd {
    register_select: LineHandle,
    enable: LineHandle,
    data_pins: [LineHandle; 4],
}

impl Hd44780Lcd {
    fn new(chip_path: &str, pins: LcdPins) -> Result<Self, gpio_cdev::Error> {
        let mut chip = Chip::new(chip_path)?;
        let register_select = request_output(&mut chip, pins.register_select, "lcd-rs")?;
        let enable = request_output(&mut chip, pins.enable, "lcd-enable")?;
        let data_pins = [
            request_output(&mut chip, pins.data4, "lcd-d4")?,
            request_output(&mut chip, pins.data5, "lcd-d5")?,
            request_output(&mut chip, pins.data6, "lcd-d6")?,
            request_output(&mut chip, pins.data7, "lcd-d7")?,
        ];

        Ok(Self {
            register_select,
            enable,
            data_pins,
        })
    }

    fn initialize(&mut self) -> Result<(), gpio_cdev::Error> {
        sleep(Duration::from_millis(50));
        self.register_select.set_value(0)?;
        self.enable.set_value(0)?;

        self.write_nibble(0x03)?;
        sleep(Duration::from_millis(5));
        self.write_nibble(0x03)?;
        sleep(Duration::from_micros(200));
        self.write_nibble(0x03)?;
        sleep(Duration::from_micros(200));
        self.write_nibble(0x02)?;
        sleep(Duration::from_micros(200));

        self.command(0x28)?;
        self.command(0x08)?;
        self.clear_display()?;
        self.command(0x06)?;
        self.command(0x0c)?;
        Ok(())
    }

    fn clear_display(&mut self) -> Result<(), gpio_cdev::Error> {
        self.command(0x01)?;
        sleep(CLEAR_DISPLAY_TIME);
        Ok(())
    }

    fn move_cursor_to_first_line(&mut self) -> Result<(), gpio_cdev::Error> {
        self.command(0x80)
    }

    fn move_cursor_to_second_line(&mut self) -> Result<(), gpio_cdev::Error> {
        self.command(0xc0)
    }

    fn write_text(&mut self, text: &str) -> Result<(), gpio_cdev::Error> {
        self.register_select.set_value(1)?;
        for byte in text.bytes() {
            self.write_byte(byte)?;
        }
        Ok(())
    }

    fn command(&mut self, value: u8) -> Result<(), gpio_cdev::Error> {
        self.register_select.set_value(0)?;
        self.write_byte(value)?;
        sleep(COMMAND_SETTLE_TIME);
        Ok(())
    }

    fn write_byte(&mut self, value: u8) -> Result<(), gpio_cdev::Error> {
        self.write_nibble(value >> 4)?;
        self.write_nibble(value & 0x0f)?;
        sleep(Duration::from_micros(50));
        Ok(())
    }

    fn write_nibble(&mut self, nibble: u8) -> Result<(), gpio_cdev::Error> {
        for (bit_index, data_pin) in self.data_pins.iter().enumerate() {
            data_pin.set_value(nibble_bit(nibble, bit_index))?;
        }

        sleep(Duration::from_micros(1));
        self.enable.set_value(1)?;
        sleep(ENABLE_PULSE_TIME);
        self.enable.set_value(0)?;
        sleep(ENABLE_PULSE_TIME);
        Ok(())
    }
}

fn request_output(
    chip: &mut Chip,
    line_number: u32,
    consumer: &str,
) -> Result<LineHandle, gpio_cdev::Error> {
    chip.get_line(line_number)?
        .request(LineRequestFlags::OUTPUT, 0, consumer)
}

fn nibble_bit(nibble: u8, bit_index: usize) -> u8 {
    u8::from((nibble & (1 << bit_index)) != 0)
}

fn usage(program_name: &str) -> String {
    format!(
        "usage: {program_name} [RS E D4 D5 D6 D7]\n\
         default:       {program_name} 4 17 22 23 24 25\n\
         GPIO numbers use BCM numbering, not physical pin numbers"
    )
}

fn parse_pins() -> LcdPins {
    let mut arguments = env::args();
    let program_name = arguments
        .next()
        .unwrap_or_else(|| "pi_lcd_hello".to_string());
    let pin_arguments: Vec<String> = arguments.collect();

    if pin_arguments.len() == 1 && (pin_arguments[0] == "--help" || pin_arguments[0] == "-h") {
        println!("{}", usage(&program_name));
        process::exit(0);
    }

    if pin_arguments.is_empty() {
        return DEFAULT_PINS;
    }

    if pin_arguments.len() != 6 {
        eprintln!("{}", usage(&program_name));
        process::exit(2);
    }

    let mut numbers = [0_u32; 6];
    for (index, argument) in pin_arguments.iter().enumerate() {
        match argument.parse::<u32>() {
            Ok(number) => numbers[index] = number,
            Err(_) => {
                eprintln!("invalid GPIO number '{argument}'\n{}", usage(&program_name));
                process::exit(2);
            }
        }
    }

    let pins = LcdPins {
        register_select: numbers[0],
        enable: numbers[1],
        data4: numbers[2],
        data5: numbers[3],
        data6: numbers[4],
        data7: numbers[5],
    };

    if !pins_are_unique(pins) {
        eprintln!("GPIO numbers must be unique\n{}", usage(&program_name));
        process::exit(2);
    }

    pins
}

fn pins_are_unique(pins: LcdPins) -> bool {
    let list = pins.as_list();
    for outer_index in 0..list.len() {
        for inner_index in (outer_index + 1)..list.len() {
            if list[outer_index] == list[inner_index] {
                return false;
            }
        }
    }
    true
}

fn main() -> Result<(), Box<dyn Error>> {
    let pins = parse_pins();
    let mut lcd = Hd44780Lcd::new(GPIO_CHIP_PATH, pins)?;

    lcd.initialize()?;
    lcd.move_cursor_to_first_line()?;
    lcd.write_text("HELLO WORLD")?;
    lcd.move_cursor_to_second_line()?;
    lcd.write_text("PI GPIO TEST")?;

    println!(
        "wrote HELLO WORLD to LCD using GPIO pins {:?}",
        pins.as_list()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nibble_bit_zero_is_d4() {
        assert_eq!(nibble_bit(0b0001, 0), 1);
        assert_eq!(nibble_bit(0b0001, 1), 0);
        assert_eq!(nibble_bit(0b0001, 2), 0);
        assert_eq!(nibble_bit(0b0001, 3), 0);
    }

    #[test]
    fn nibble_bit_three_is_d7() {
        assert_eq!(nibble_bit(0b1000, 0), 0);
        assert_eq!(nibble_bit(0b1000, 1), 0);
        assert_eq!(nibble_bit(0b1000, 2), 0);
        assert_eq!(nibble_bit(0b1000, 3), 1);
    }

    #[test]
    fn default_pins_do_not_conflict_with_device_id_pins() {
        let device_id_pins = [5, 6, 13, 16, 19];
        for lcd_pin in DEFAULT_PINS.as_list() {
            assert!(!device_id_pins.contains(&lcd_pin));
        }
    }
}
