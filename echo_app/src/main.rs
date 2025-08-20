use std::io;

fn main() {
    println!("Hello, enter quit to exit the program");
loop{
let mut input = String::new();
io::stdin().read_line(&mut input).expect("failed to read input");
 if input.trim() == "quit" {
            println!("Goodbye!");
            break; // This exits the loop
        }
println!("Input received: {}",input);
}
}
