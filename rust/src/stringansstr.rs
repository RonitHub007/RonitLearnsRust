pub fn stringansstr() {
    /*
       When to Use String and &str
       String: When you need to own the data and modify it.
       &str: When you have a reference to a string slice.
    */
    let s = String::from("hello");
    let len = s.len();
    println!("The length of s is: {}", len);

    println!("The value of s is: {}", s);

    let s2 = s;
    println!("The value of s2 is: {}", s2);

    let slice = &s2[0..2];
    println!("The value of slice is: {}", slice);

    // Multiline String literal
    let s3 = r#"
    This is a multiline string literal.
    It can span multiple lines.
    "#;
    println!("The value of s3 is: {}", s3);

    // Deref Coercion
    let s4 = "hello";
    println!("The value of s4 is: {}", s4);
    let s5 = &s4;
    println!("The value of s5 is: {}", s5);

    // Slice to &str
    let s6 = "hello rUST".to_string();
    println!("The value of s6 is: {}", s6);
}
