# Opis programu `guessing_game`

Poniżej wyjaśniono działanie poszczególnych elementów programu.

## Importy

- `use std::io;` — importuje moduł wejścia i wyjścia z biblioteki standardowej. W tym programie służy do pobrania standardowego wejścia przez `io::stdin()`.
- `use std::cmp::Ordering;` — importuje typ wyliczeniowy `Ordering`, który opisuje wynik porównania dwóch wartości:
  - `Less` — pierwsza wartość jest mniejsza,
  - `Equal` — wartości są takie same,
  - `Greater` — pierwsza wartość jest większa.
- `use rand::Rng;` — importuje cechę (trait) `Rng`, dzięki której typ generatora losowego, np. `rand::thread_rng()`, udostępnia metody takie jak `gen_range`.
- `use colored::*;` — importuje elementy biblioteki `colored`, dzięki którym napisy można formatować metodami takimi jak `.red()` i `.green()`.

Biblioteki `rand` i `colored` muszą być wpisane w sekcji `[dependencies]` pliku `Cargo.toml`, np.:

```toml
rand = "0.5.5"
colored = "2.0.0"
```

Po zmianie zależności można uruchomić `cargo build` lub bezpośrednio `cargo run`. `cargo run` też pobierze i zbuduje potrzebne zależności.

## Funkcja `main`

- `fn main() {` — rozpoczyna funkcję główną programu.
- `println!("Guess the number!");` — wypisuje tekst na standardowe wyjście i dodaje znak nowej linii.
- `let secret_number = rand::thread_rng().gen_range(1, 101);` — tworzy generator losowy dla bieżącego wątku i generuje liczbę. Przy wersji `rand = "0.5.5"` zapis `gen_range(1, 101)` oznacza zakres od `1` do `100` (górna granica jest wyłączna).
- `println!("Secret number is: {}", secret_number);` — wypisuje wylosowaną liczbę. W normalnej grze jest to zwykle usuwane, bo ujawnia odpowiedź.
- `println!("Please input your guess");` — prosi użytkownika o wpisanie liczby.

## Pętla gry

- `loop {` — uruchamia nieskończoną pętlię. Program wychodzi z niej przez `break` dopiero po trafieniu.
- `let mut guess = String::new();` — tworzy pusty, zmienny napis `String`. Jest zmienny, bo `read_line(&mut guess)` będzie dopisywać do niego tekst wpisany przez użytkownika.
- `io::stdin()` — zwraca uchwyt do standardowego wejścia.
- `.read_line(&mut guess)` — odczytuje linię z wejścia i zapisuje ją do zmiennej `guess`.
- `.expect("Failed to read Line");` — przerywa program z komunikatem paniki, jeśli odczyt nie powiedzie się. Nie wypisuje danych użytkownika.

## Parsowanie wpisanej liczby

```rust
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => continue,
};
```

- `guess.trim()` — usuwa z początku i końca napisu niepotrzebne białe znaki, np. znak końca linii.
- `parse()` — próbuje zamienić napis na wskazany typ `u32`.
- `u32` — 32-bitowa liczba całkowita bez znaku.
- `Ok(num) => num` — gdy parsowanie się powiedzie, liczba zostaje przypisana do nowej zmiennej `guess`.
- `Err(_) => continue` — gdy wpis nie jest poprawną liczbą, pomija resztę bieżącej iteracji i przechodzi do kolejnego pytania.
- `println!("You guessed: {}", guess);` — wypisuje wpisaną liczbę.

## Porównanie z liczbą losową

- `match guess.cmp(&secret_number)` — porównuje wpisaną liczbę `guess` z liczbą losową `secret_number` i zwraca `Ordering`.
- `Ordering::Less => println!("{}", "Too small!".red());` — wykonuje się, gdy wpisana liczba jest za mała; tekst jest czerwony.
- `Ordering::Greater => println!("{}", "Too big!".red());` — wykonuje się, gdy wpisana liczba jest za duża; tekst jest czerwony.
- `Ordering::Equal => { ... }` — wykonuje się po trafieniu.
- `println!("{}", "You win!".green());` — wypisuje zielony komunikat o wygranej.
- `break;` — kończy pętlę i tym samym kończy działanie programu po trafieniu.

## Uwagi

- Nazwa pliku projektu to w rzeczywistości `geussing_game` z literówką. Nazwę można zmienić opcjonalnie, np. na `guessing_game`, ale wymagałoby to zmiany katalogu i pola `name` w `Cargo.toml`.
- W `rand` 0.5.5 zapis `gen_range(1, 101)` jest poprawny dla tego projektu. W nowszych API `rand` często używa się składni `gen_range(1..=100)`.
