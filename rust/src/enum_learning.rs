#[derive(Debug, PartialEq)]
enum Color {
    Red,
    Green,
    Blue,
    Rgba(u8, u8, u8, f32),
    Hex(String),
}
pub fn enum_learning_revise() {
    // Enums are used to define a type that can be one of several possible variants.
    let first_color = Color::Rgba(255, 0, 0, 1.0);
    let second_color = Color::Hex("#FF0000".to_string());
    let third_color = Color::Red;
    let fourth_color = Color::Green;
    let fifth_color = Color::Blue;

    // Derive attributes = Debug and PartialEq
    println!("{:?}", first_color);
    println!("{:?}", second_color);
    println!("{:?}", third_color);
    println!("{:?}", fourth_color);
    println!("{:?}", fifth_color);

    println!("{}", Color::Green == Color::Green);
    println!("{}", Color::Green == Color::Red);

    // Option = Some(11) | None
    let x: Option<i32> = None;
    let y: Option<i32> = Some(11);

    println!("{:?}", x);
    println!("{:?}", y);
    // Result = Ok(10) | Err("")
    let res: Result<u32, String> = Ok(5);
    let res: Result<u32, String> = Err("Something went wrong".to_string());

    println!("{:?}", res);
}
