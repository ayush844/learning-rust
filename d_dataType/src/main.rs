fn main() {
    println!("Hello, world!");


    // Scalar Types – single value (Integer, Floating-Point, Boolean, Character)

    // Integer type
    // signed(i) & unsigned(u)
    // length: 8, 16, 32, 64, 128


    // Compound Types – multiple values (Tuple, Array)

    // Ownership-related Types - String Types ( &str, String )

    // Custom / User-defined - Struct, Enum

    // Reference Types - &, &mut


    //----------------------------- scalar type -----------------------------

    // integer type
    let no = 2;
    println!("{}", no);

    // boolean type
    let is_male = true;
    println!("{}", is_male);

    // character
    let chart = 'a';
    println!("{}", chart);

    // float
    let dec = 78.9;
    println!("{}", dec);


    //----------------------------- compound type -----------------------------

    // tuple


    let tup = (32, 43, 56);
    // println!("{}", tup); // will give error
    println!("{:?}", tup);  // use default formatter to print tupple
    println!("The value at index 1 is: {}", tup.1);

    let tup2: (i32, u64, f32, char) = (1, 2, 3.0, 'a');
    println!("{:?}", tup2);

    // in tuple we can not add more elements

    // we can only change the value of the elements of the tuple( that also only when it is a mutable variable)

    let mut tup3 = (1, 2, 3, 'a');
    tup3.0 = 45;
    println!("{:?}", tup3);


    // array

    let arr = [1, 2, 3, 4, 5];
    println!("{:?}", arr);
    println!("{}", arr[0]);


}

// OUTPUT:

// ❯ cargo run

// Hello, world!
// 2
// true
// a
// 78.9
// (32, 43, 56)
// The value at index 1 is: 43
// (1, 2, 3.0, 'a')
// (45, 2, 3, 'a')
// [1, 2, 3, 4, 5]
// 1
