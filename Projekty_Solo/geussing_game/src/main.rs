use std::io;            // Domyslna/Standardowa biblioteka do np odczytu wpisywanych danych do konsoli
use std::cmp::Ordering; // biblioteka umoliwia porównianie dwuch rzeczy
use rand::Rng;          // Aby dodac mozliwosc odczytywania randomowych licz trzeba wejść w Cargo.toml trzeba dpisać rand = "0.5.5" w nawiasach to wersja po czym trzeba w konsoli wpisać cargo buld
use colored::*;         // Dodanie kolorów Wpisanie do Carto.toml colored = "2.0.0"
fn main() {
    // Wypisywanie np tekstu do konsoli
    println!("Guess the number!");
    let secret_number = rand::thread_rng() .gen_range(1, 101); // .gen_range to funkcja która umoliwia generowania losowych liczb 
    println!("Secret number is: {}", secret_number);           // Pokazanie zawartości secret_number w konsoli
    println!("Please input your guess");
    loop{ // pentla nieskończona zakończy się dopiero po odgadnięciu
        let mut guess = String::new(); // zmienna string guess ("mut" daje moliwość zmiany danych w zmiennej)

        io::stdin() // daje input do konsoli
            .read_line(&mut guess)          // Odczyt danych od urztkownika
            .expect("Failed to read Line"); // Jeśli nie dostanie doanych wypisuj 

        let guess: u32 =  match guess.trim().parse(){
            Ok(num) => num,
            Err(_)  => continue,
        }; // Zmiana typu z zmiennej z String na int 32
        println!("You guessed: {}", guess); // Pokazanie zawartości guess w konsoli

        match guess.cmp(&secret_number){ // Sprawdzenie podobieństwa
            Ordering::Less    => println!("{}", "Too small!".red()), // Dodanie czerwonego tekstu
            Ordering::Greater => println!("{}", "Too big!".red()),   // Dodanie czerwonego tekstu
            Ordering::Equal   => {
                println!("{}", "You win!".green()); // Dodanie zielonego tekstu
                break; // Zakonczenie programu po zgadnieciu
            },
        }
    }
}
