fn main() {
    println!("Hello, world!");
}

#[test]
fn hello_test() {
    println!("hello didit");
}

#[test]
fn test_variable() {
    let name = "violet evergarden";
    println!("hello {}", name);
}

#[test]
fn test_mutable() {
    let mut name = "violet evergarden";
    println!("hello {}",name);

    name = "itachi uchiha";
    println!("hello {}",name);
}

#[test]
fn static_typing() {
    let name= "violet evegarden";
    println!("hello {}",name);

    //ini bakal error karna rust static typing string g bisa berubah ke int
    //name = 10;
    //println!("hello {}",name);
}


#[test]
fn shadowing() {
    //memakai nama yg sama pada variable yg berbeda tpi varibale yg pertama bakal tertut
    let name = "violet evegarden";
    println!("hello {}", name);

    let name = 10;
    println!("hello {}", name);
}