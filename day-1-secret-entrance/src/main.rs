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
        arrow += line_to_int(&line)?;

        arrow = ((arrow % 100) + 100) % 100; 
        if arrow + line_to_int(&line)? >= 100 {

        }

        if arrow == 0 {
            counter += 1;
        } 

    }

    println!("{}", counter);

    Ok(())
}