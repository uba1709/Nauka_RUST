// Rust ma (+ i -) oraz unsigned
// intiger (tylko dodatnie) mają rózne rozmiary
// i8, i16, i32, i64, i128: Zwykłe liczby całkowite
// u8, u16, u32, u64, u128: tylko liczby całkowite dodatnie jak da sie ujemną pokaze sie błąd
// róznica miedzy np i8 a i16 to ile jak duza liczba sie zmiesci w tej zmiennej tym wiekrsza tym wiecej miejsca
// np dla i32 (32 bits) a i64 (64 bits)
// Zasięg :
    // i32 - 2147483647
    // i64 - 9223372036854775807
    // jesli liczba będzie wiekrza niz pomieści zmienna będzie błąd

// Typy zmiennoprzecinkowe  Floats (np f32) np liczba 3.14
// Boolean to prawda lub falsz
// Char to zmienna z jednym znakiem np 'a'

fn main() {
    let x: i32 = -42;
    let y: u64 = 100;
    println!("Zwykła liczba całkowita: {}", x);
    println!("liczba całkowita tylko dodatnia: {}", y);

    let i: i32 = 2147483647;
    let e: i64 = 9223372036854775807;
    println!("Zwykła liczba całkowita najwieksza dla i32: {}", i);
    println!("Zwykła liczba całkowita najwieksza dla i64: {}", e);

    let pi: f64 = 3.14;
    println!("Liczba pi: {}", pi);

    let is_snowing: bool = true;
    println!("Czy pada śnieg: {}", is_snowing);

    let letter: char = 'a';
    println!("Pierwsza litera alfabetu to: {}", letter);

}
