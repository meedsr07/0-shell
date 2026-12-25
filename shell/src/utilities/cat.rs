use std::fs::File;
use std::io::{self, Read, Write};

pub fn cat(args: &[String]) {
    if args.is_empty() {
        let mut input = io::stdin();
        let mut output = io::stdout();

        let mut buffer = [0; 1024];

        loop {
            let n = input.read(&mut buffer).unwrap();

            if n == 0 {
                break;
            }

            output.write_all(&buffer[..n]).unwrap();
        }
    } else {
        for path in args {
            let mut file = match File::open(path) {
                Ok(file) => file,
                Err(error) => {
                    eprintln!("cat: {}: {}", path, error);
                    continue;
                }
            };
            let mut content = String::new();

            match file.read_to_string(&mut content) {
                Ok(_) => print!("{}", content),
                Err(error) => eprintln!("cat: {}: {}", path, error),
            }
        }
    }
}