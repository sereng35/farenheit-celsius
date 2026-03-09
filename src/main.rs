/*
By: <Seren Greig>
Date: 2026-03-09
Program Details: <A program to convert fahrenheit to celsius>
*/
use std::io;
fn main() {
    let mut input = String::new();
    println!("Please enter a degree in farenheit:");
    io::stdin().read_line(&mut input).expect("Failed to read line");

   
    let fahrenheit = input.trim().parse::<f32>();
   
    if let Ok(fahrenheit) = fahrenheit {
         let celsius = (fahrenheit - 32.0) * 5.0 / 9.0;
          println!("{} degrees fahrenheit is {} degrees celsius", fahrenheit, celsius);
    } else {
        println!("ERROR: Please enter a number");
    }
   
}
