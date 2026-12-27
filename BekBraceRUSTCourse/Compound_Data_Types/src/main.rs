// złożone typy danych
// arrays, tuples, slices, strings (slice string)
// Typ danych; ilość miejsc w tablicy  
// Aby wiswietlic tablice trzeba wpisac w nawiast {:?}
// .to_string() potrzebne do tabeli takiej jak human w tym programie
// Slices: [1,2,3,4,5] oszczędza czas do alikacji w pamięci dodając & do typu danych (&i32) raz do tabeli np (&[1,2,3,4,5])
fn main() {
               // Typ danych; ilość miejsc w tablicy  
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    // Aby wiswietlic tablice trzeba wpisac w nawiast {:?}
    println!("Liczby w tablicy: {:?}", numbers);

    let fruits: [&str; 3] = ["Apple", "Banana", "Orange"];
    println!("fruits Array: {:?}", fruits);
    println!("fruits Array 1st element: {:?}", fruits[0]);
    println!("fruits Array 2nd element: {:?}", fruits[1]);
    println!("fruits Array 3rd element: {:?}", fruits[2]);

    // Tuples
    let humen: (String, i32, bool) = ("Alice".to_string(), 30, false);
    println!("Human Tuple: {:?}", humen);

    let my_mix_tuple = ("Kratos", 23, true, [1,2,3,4,5]);
    println!("Mix Tuple: {:?}", my_mix_tuple);

    let number_slices: &[i32] = &[1,2,3,4,5];
    println!("Number slices: {:?}", number_slices);

    let animal_slices: &[&str] = &["Lion", "Elephant", "Crocodile"];
    println!("Animal slices: {:?}", animal_slices);

    let book_slices: &[&String] = &[&"IT".to_string(), &"Harry Potter".to_string(), &"ZEN".to_string()];
    println!("Book slices: {:?}", book_slices);

    // Strings Vs String Slices (&str)
    // mut daje mozliwosc zmiany danych w zmiennej
    let mut stone_cold: String = String::from("Hell, ");
    stone_cold.push_str("Yeah!");
    println!("Stone Cold Says: {}", stone_cold);

    let string: String = String::from("Hello, World!");
    // &string[0..5] daje jedynie znaki z tablicy od 0 do 5
    let slice: &str = &string[0..5];
    println!("Slice Value: {}", slice);


}
