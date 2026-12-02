use std::io;

mod day01;
mod day02;
mod utils;

fn main() -> io::Result<()> {
    day01::day01()?;
    day02::day02()?;
    Ok(())
}
