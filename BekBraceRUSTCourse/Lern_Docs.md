## Dzień 1 koniec na chapter 3
## 1 Kompilacja RUST (rustHello)
    - rustc nazwapliku.rs
    - odpalenie programu: ./nazwapliku

## 2 Tworzenie CARGO 
    - cargo new Nazwa_Projektu
    - główny program jest w src -> main.rs
    - Odpalenie programu za pomocą zargo: cargo run

## 3 Podstawowe typy danych w RUST (Primitive_Data_types)
    - Rust ma (+ i -) oraz unsigned (Tylko dodatnie)
    - intiger (tylko dodatnie) mają rózne rozmiary
    - i8, i16, i32, i64, i128: Zwykłe liczby całkowite
    - u8, u16, u32, u64, u128: tylko liczby całkowite dodatnie jak da sie ujemną pokaze sie błąd
    - róznica miedzy np i8 a i16 to ile jak duza liczba sie zmiesci w tej zmiennej tym wiekrsza tym    wiecej miejsca
    - np dla i32 (32 bits) a i64 (64 bits)
    - Zasięg :
        * i32 - 2147483647
        * i64 - 9223372036854775807
        * jesli liczba będzie wiekrza niz pomieści zmienna będzie błąd

    - Typy zmiennoprzecinkowe  Floats (np f32) np liczba 3.14
    - Boolean to prawda lub falsz
    - Char to zmienna z jednym znakiem np 'a'

## 4 złożone typy danych (Compound_Data_Types)
    - złożone typy danych
    - arrays, tuples, slices, strings (slice string)
    - Typ danych; ilość miejsc w tablicy  
    - Aby wiswietlic tablice trzeba wpisac w nawiast {:?}
    - .to_string() potrzebne do tabeli takiej jak human w tym programie
    - Slices: [1,2,3,4,5] oszczędza czas do alikacji w pamięci dodając & do typu danych (&i32) raz do tabeli np (&[1,2,3,4,5])
    - mut daje mozliwosc zmiany danych w zmiennej
    - &string[0..5] daje jedynie znaki z tablicy od 0 do 5

## 5 Funkcje (Functions)
    Coś się dopisze
    
## Dzień 2 
## 6 Ownership


    