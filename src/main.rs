use std::{cmp::max, io::{self}};

use knidos_vm::repl;

fn main() {
    loop{
    
        let mut input = String::new();
        let bytes_read = io::stdin()
            .read_line(&mut input)
            .expect("Could not read line");

        if bytes_read == 0{
            break;
        }

        let trimmed = input.trim_end();
        if trimmed.is_empty(){
            continue;
        }
        let res = repl::run(trimmed);

        match res {
            Ok(v) => println!("{}", v),
            Err(err) =>{
                let span = err.span();

                let len = max(span.end, span.start + 1);
                for x in 0..len{
                    if x < span.start{
                        print!(" ");
                    }
                    else{
                        print!("^");
                    }
                }
                println!("\nError: {}", err);
            } 
        }
    }
}
