fn main() {
    println!("VARIABLE PRACTICE");

    let a = 45; // this is immutable by default
    println!("The value of a is: {}", a);
    println!("the value of a is: {a}");
    //a= 50; // this is not allowed

    let mut b = 45; // this is mutable
    println!("The value of b is: {}", b);
    b = 50;
    println!("The value of b is: {}", b);

    let c = "Hello World";
    println!("The text in c is: {}", c);
}
