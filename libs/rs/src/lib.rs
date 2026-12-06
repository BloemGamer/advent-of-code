#[macro_use]
mod macros;
#[macro_use]
pub mod map;

use std::sync::Mutex;

pub use aoc_macros;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WhichFile
{
	Main,
	Test(i8),
}

impl WhichFile
{
	pub fn warn_on_test(&self)
	{
		if let WhichFile::Test(n) = self {
			println!("\x1b[1;31m[TEST:{}\x1b[0m]", n);
		}
	}
}

pub fn read_file(year: &str, day: &str, which_file: WhichFile) -> Vec<String>
{
	let path: String = match which_file {
		WhichFile::Main => format!("{}/txt/{}.txt", year, day),
		WhichFile::Test(test) => format!("{}/txt/{}.test{}.txt", year, day, test),
	};
	println!("{}", path);
	let file: std::fs::File = std::fs::File::open(path).expect("Can't open file");
	let reader: std::io::BufReader<std::fs::File> = std::io::BufReader::new(file);
	std::io::BufRead::lines(reader)
		.collect::<std::io::Result<Vec<_>>>()
		.unwrap()
}

pub static GLOBAL_STRING: Mutex<String> = Mutex::new(String::new());

#[cfg(test)]
#[macro_export]
macro_rules! println {
	($($arg:tt)+) => {
		{
			// Bring the trait into scope locally
			use std::fmt::Write;
			let mut gs = $crate::GLOBAL_STRING.lock().unwrap();
			writeln!(&mut *gs, $($arg)+).unwrap();
		}
	};
	() => {
		{
			use std::fmt::Write;
			let mut gs = $crate::GLOBAL_STRING.lock().unwrap();
			writeln!(&mut *gs, "").unwrap();
		}
	};
}

#[cfg(not(test))]
#[macro_export]
macro_rules! println {
    ($($args:tt)*) => {
        std::println!($($args)*)
    };
}

#[cfg(test)]
#[macro_export]
macro_rules! print {
	($($arg:tt)+) => {
		{
			use std::fmt::Write;
			let mut gs = $crate::GLOBAL_STRING.lock().unwrap();
			write!(&mut *gs, $($arg)+).unwrap();
		}
	};
	() => {};
}

#[cfg(not(test))]
#[macro_export]
macro_rules! print {
    ($($args:tt)*) => {
        std::print!($($args)*)
    };
}
