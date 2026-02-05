use std::io;

fn main() {
    let mut input = String::new();
    let mut input2 = String::new();

    io::stdin().read_line(&mut input).unwrap();
    io::stdin().read_line(&mut input2).unwrap();

    let my_int: i32 = input.trim().parse().unwrap(); 
    let my_int2: i32 = input2.trim().parse().unwrap();

    println!("Output {}", my_int + my_int2);        
}
