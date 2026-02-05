use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let mut first_number = String::new();
    let mut second_number = String::new();

    let mut operator = String::new();
    let mut first_number_processed: bool = false; 
    for c in input.chars() {
        if c.is_numeric() {
            if !first_number_processed {
                first_number.push(c);
            } else {
                second_number.push(c);
            }
            println!("Char is numeric!");
        } else {
            operator = c.to_string(); 
            first_number_processed = true;
        }
    }
    println!("{}", first_number); 
    println!("{}", second_number);
    println!("{}", operator); 
}

