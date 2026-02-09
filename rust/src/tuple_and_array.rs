pub fn tuple_and_array() {
    let t = (1, 2, 3);
    println!("The value of t is: {:#?}", t);

    let (a, b, c) = t;
    println!("The value of a is: {:#?}", a);
    println!("The value of b is: {:#?}", b);
    println!("The value of c is: {:#?}", c);

    let nested_tuple = ((1, 2), (3, 4));
    println!("The value of nested_tuple is: {:#?}", nested_tuple);

    // let ((a, b), (c, d)) = nested_tuple;
    println!("The value of a is: {:#?}", nested_tuple.0.0);
    println!("The value of b is: {:#?}", nested_tuple.0.1);
    println!("The value of c is: {:#?}", nested_tuple.1.0);
    println!("The value of d is: {:#?}", nested_tuple.1.1);

    // Array
    let arr: [u32; 3] = [1, 2, 3];
    println!("The value of arr is: {:#?}", arr);

    let mut arr: [u32; 3] = [1, 2, 3];
    arr[0] = 4;
    println!("The value of arr is: {:#?}", arr);

    let arr: [u32; 10] = [0; 10]; // This will fill the array with 0's till 10th position
    println!("The value of arr is: {:#?}", arr);

    // Slice
    let slice = &arr[0..2]; // This will create a slice of the array from index 0 to 2
    println!("The value of slice is: {:#?}", slice);

    let all_slice = &arr[..];
    println!("The value of all_slice is: {:#?}", all_slice);
}
