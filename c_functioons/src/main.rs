fn main() {
    println!("Hello, world!");

    first_fn();

    // passing single parameter
    second_fn(56);

    // passing multiple parameters
    third_fn(78, 'a'); // char is always in a single quote

    let double = fourth_fn(10);
    println!("The value of double is: {}", double);

    // expressions
    fifth_fn();

    // return value
    let x = return_fn(10);
    println!("The value of x is: {}", x);
}


fn first_fn() {
    println!("this is the first function");
}

// single poarams
fn second_fn(x: i32){
    println!("The value of x is: {}", x);
}


// multiple params
fn third_fn(x: i32, y: char) {
    println!("The value of x here is: {}", x);
    println!("The value of y here is: {}", y);

}


// expressions - it returns a value
fn fourth_fn(x: i32) -> i32 {
    let y = 2 * x;
    y   // no semicolon at the end of the expression to return the value
}

// expressions
fn fifth_fn() {
    let y = {
        let x = 9;
        x + 1
    };
    println!("The value of y is: {}", y);
}


// return value from function
fn return_fn(x: i32) -> i32 {
    let y = 2 * x;
    y
}

// final output:

//  ~/Desktop/rust_tutorial/c_functioons
// ❯ cargo run
//    Compiling c_functioons v0.1.0 (/Users/ayushsharma/Desktop/rust_tutorial/c_functioons)
//     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s
//      Running `target/debug/c_functioons`
// Hello, world!
// this is the first function
// The value of x is: 56
// The value of x here is: 78
// The value of y here is: a
// The value of double is: 20
// The value of y is: 10
// The value of x is: 20
