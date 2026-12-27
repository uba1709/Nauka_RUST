use std::io;
use std::cmp::Ordering;
use rand::Rng;
use colored::*;
fn main() {
    let mut zgadnij = String::new();
    let randomowa_liczba = rand::thread_rng() .gen_range(1, 101); 
    println!("=== Zgadnij liczbe === ");
    loop{
        println!("Podaj liczbe do zgadnięcia: ");
        io::stdin()
            .read_line(&mut zgadnij)
            .expect("Podaj liczbe");
        let zgadnij: u32 = match zgadnij.trim() .parse(){
            Ok(num) => num,
            Err(_)  => continue,
        };

        match zgadnij.cmp(&randomowa_liczba){
            Ordering::Less    => println!("{}", "Za mało".red()),
            Ordering::Greater => println!("{}", "Za duzo".red()),
            Ordering::Equal   => {
                println!("{}", "Zgadłeś!".green());
                break;
            }
        };
    }
}
