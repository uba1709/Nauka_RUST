
fn hello_world(){
    println!("Hello, Rust");
}

fn tell_height(height: u32){
    println!("My height is: {} cm.", height);
}

fn human_id(name: &str, age: u32, height: f32){
    println!("My name is {}, I am {} years old, and my height is {} cm.",  name, age, height);
}

fn add(a: i32, b: i32) -> i32{
    a + b
}

fn calculate_bmi(weight_kg: f64, height_m: f64) -> f64{
    weight_kg / (height_m * height_m)
}

fn main() {
    hello_world();
    tell_height(181);
    human_id("Jakub", 17, 181.0);
    let _X = {
        let price = 5;
        let qty = 10;
        price * qty
    };
    println!("Result is: {:?}", _X);
    let y = add(4 ,6);
    println!("Value of y is: {}", y);
    println!("Value of y is: {}", add(4, 6));

    println!("your BMI is: {}", calculate_bmi(58.0, 181.0));
}
