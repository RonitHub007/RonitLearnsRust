pub fn var_and_type_revise() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    // MIN AND MAX OF i32
    println!("The minimum value of i32 is: {}", i32::MIN);
    println!("The maximum value of i32 is: {}", i32::MAX);

    // MIN AND MAX OF u32
    println!("The minimum value of u32 is: {}", u32::MIN);
    println!("The maximum value of u32 is: {}", u32::MAX);

    // MIN AND MAX OF i64
    println!("The minimum value of i64 is: {}", i64::MIN);
    println!("The maximum value of i64 is: {}", i64::MAX);

    // MIN AND MAX OF u64
    println!("The minimum value of u64 is: {}", u64::MIN);
    println!("The maximum value of u64 is: {}", u64::MAX);

    // MIN AND MAX OF i128
    println!("The minimum value of i128 is: {}", i128::MIN);
    println!("The maximum value of i128 is: {}", i128::MAX);

    // MIN AND MAX OF u128
    println!("The minimum value of u128 is: {}", u128::MIN);
    println!("The maximum value of u128 is: {}", u128::MAX);

    // MIN AND MAX OF isize
    println!("The minimum value of isize is: {}", isize::MIN);
    println!("The maximum value of isize is: {}", isize::MAX);

    // MIN AND MAX OF usize
    println!("The minimum value of usize is: {}", usize::MIN);
    println!("The maximum value of usize is: {}", usize::MAX);

    // MIN AND MAX OF f32
    println!("The minimum value of f32 is: {}", f32::MIN);
    println!("The maximum value of f32 is: {}", f32::MAX);

    // MIN AND MAX OF f64
    println!("The minimum value of f64 is: {}", f64::MIN);
    println!("The maximum value of f64 is: {}", f64::MAX);

    // BOOLEAN
    let b = true;
    println!("The value of b is: {b}");

    // CHAR
    let c = 'a';
    println!("The value of c is: {c}");

    // TUPLE
    let t = (1, 2, 3);
    println!("The value of t is: {:#?}", t);

    // ARRAY
    let a = [1, 2, 3];
    println!("The value of a is: {:#?}", a);

    // SLICE
    let s = &a[0..2];
    println!("The value of s is: {:#?}", s);

    // Type Conversion
    let t1 = 10.0;

    let t2 = t1 as i32;
    println!("The value of t2 is: {:#?}", t2 + 23);

    // Overflow
    let t3 = i32::MAX - 1;
    println!("The value of t3 is: {:#?}", t3 + 1);

    // Underflow
    let t4 = i32::MIN + 1;
    println!("The value of t4 is: {:#?}", t4 - 1);

    // checked_add & wrapping_add
    let t5 = i32::MAX;
    println!("The value of t5 is: {:#?}", t5.checked_add(1));
    println!("The value of t5 is: {:#?}", t5.wrapping_add(1));

    // checked_sub & wrapping_sub
    let t6 = i32::MIN;
    println!("The value of t6 is: {:#?}", t6.checked_sub(1));
    println!("The value of t6 is: {:#?}", t6.wrapping_sub(1));

    // checked_mul & wrapping_mul
    let t7 = i32::MAX;
    println!("The value of t7 is: {:#?}", t7.checked_mul(2));
    println!("The value of t7 is: {:#?}", t7.wrapping_mul(2));

    // checked_div & wrapping_div
    let t8 = i32::MAX;
    println!("The value of t8 is: {:#?}", t8.checked_div(2));
    println!("The value of t8 is: {:#?}", t8.wrapping_div(2));
}

/*

In Rust, when you perform arithmetic that exceeds the capacity of a variable (like adding 1 to the maximum possible value), it's called Integer Overflow.

Rust provides several methods to explicitly handle how overflow should behave. Both checked_add and wrapping_add are tools to manage this.

1. checked_add (Safe Addition)
checked_add performs the addition and returns an Option.

If no overflow occurs: It returns Some(result).
If overflow occurs: It returns None instead of crashing (panicking) your program.
This is the "standard" safe way to handle potential overflows because it forces you to check if the operation was successful.

Example from your code:

rust
let t5 = i32::MAX; // 2,147,483,647
println!("{:?}", t5.checked_add(1)); // Prints: None
2. wrapping_add (Circular Addition)
wrapping_add performs the addition and "wraps around" if it hits the boundary. It follows the rules of two's complement arithmetic.

Max value + 1 becomes the Min value.
It never returns an error or panics, even in debug mode.
This is useful for low-level algorithms like hashing or cryptography where "wrapping" is the intended behavior.

Example from your code:

rust
let t5 = i32::MAX; //  2,147,483,647
println!("{:?}", t5.wrapping_add(1)); // Prints: -2147483648 (which is i32::MIN)
Summary Comparison
Method	Return Type	On Overflow
checked_add	Option<T>	Returns None
wrapping_add	T	Wraps around to the other end (e.g., Max to Min)
Normal +	T	Panics in debug mode; Wraps in release mode
Why use them?
In Rust, the behavior of the + operator changes depending on whether you are running in Debug or Release mode.

In Debug: t3 + 1 will panic (crash).
In Release: t3 + 1 will wrap (logic error).
Using checked_add or wrapping_add makes your code's behavior explicit and consistent regardless of the build mode.

*/
