fn main() {
    let mut name = "Yannick"; // using mut to make it mutable

    let firstName = "Bebongnchu";
    let lastName = "Yannick";

    println!("Hello, world!");

    println!("Hello, {name}!"); // macros are represented by the !

    println!("Hello, {} {lastName}", firstName);

    let data = [1, 2, 3, 4];

    println!("{data:?}");
    // println!("{}", );
}
