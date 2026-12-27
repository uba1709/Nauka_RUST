
fn dodawanie(a: i64, b: i64) -> i64{
    a + b
}

fn main() {
    let numbers: [i32; 5] = [1,2,3,4,5];
    println!("Liczby z tabeli: {:?}", numbers);

    let animal_slices: &[&str] = &["Lion", "Elephant", "Crocodile"];
    println!("Animal slices: {:?}", animal_slices);

    let humen_data: (String, u32, bool) = ("Kamil".to_string(), 23, true);
    println!("Dane: {:?}", humen_data);

    println!("Wynik dodawania to: {}", dodawanie(9123, 4223));
    let _Y = {
        let oad: i32 = 9812;
        let dua: i32 = 413;
        oad * dua
    };

    println!("Wynik _Y: {}", _Y);
}
