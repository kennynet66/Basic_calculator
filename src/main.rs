use std::env::{args, Args};

fn main() {
    // declaring a variable to hold command line arguments
    let mut args: Args = args();
    
    // nth method to access the command line arguments by index
     let first = args.nth(1).unwrap();
     let operator = args.nth(0).unwrap().chars().next().unwrap();
     let second = args.nth(0).unwrap();

     let first_number = first.parse::<f32>().unwrap();
     let second_number = second.parse::<f32>().unwrap();
     let result = operate(operator, first_number, second_number);
    println!("{:?}", output(first_number, operator, second_number, result));
}

fn operate(operator: char, first_number: f32, second_number: f32) -> f32{
   // Using match
   match operator {
    '+' => first_number + second_number,
    '-' => second_number - second_number,
    '/' => second_number / second_number,
    '*' | 'x' | 'X' => second_number * second_number,
    _ => panic!("Invalid operator used")
   }
}

fn output(first_number: f32, operator: char, second_number: f32, result: f32) -> String {
    format!("{} {} {} = {}", first_number, operator, second_number, result)
}