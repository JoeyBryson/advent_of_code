use std::{env, fs::File, io::{BufRead, BufReader}};

fn line_to_int(line: &str) -> Result<i16, &'static str> {
    let mut chars = line.chars();
    match chars.next().ok_or("not a valid character")? {
        'L' => {
            let num: i16 = chars.collect::<String>().parse().map_err(|_| "parse error")?;
            Ok(-num)
        },
        'R' => {
            let num: i16 = chars.collect::<String>().parse().map_err(|_| "parse error")?;
            Ok(num)
        },
        _ => Err("not valid instruction"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .expect("Usage: program <file_path>");

    let file = File::open(&path)?;
    let reader = BufReader::new(file);
    let mut arrow: i16 = 50;
    let mut counter: i16 = 0;

    for line in reader.lines() {
        let line = line?;
        let move_dial = line_to_int(&line)?;
        let up_or_down = move_dial.is_positive();
        let increment = if up_or_down { 1 } else { -1 };

        for _ in 0..move_dial.abs() {
            arrow += increment;
            if arrow == -1 {
                arrow = 99;
            }
            if arrow == 100 {
                arrow = 0;
            }
            if arrow == 0 {
                counter += 1;
            }
        }


    }

    println!("{}", counter);

    Ok(())
}
