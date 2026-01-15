fn main() {
    println!("Hello, world!");

    first();

    second();

    third();
}

fn first() {
    let no = 4;

    if no < 5 {
        println!("no is less than 5");
    } else {
        println!("no is greater than 5");
    }
}


fn second() {
    let no = 5;

    if no % 4 == 0 {
        println!("no is divisible by 4");
    } else if no % 6 == 0{
        println!("no is divisible by 6");
    } else {
        println!("no is not divisible by 4 or 6");
    }
}


fn third() {
    let condition = true;

    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {}", number);
}

// single line comment

/*
    multiple line comment
*/