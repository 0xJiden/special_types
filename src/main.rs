// Slices

/*
fn main(){
    let arr = [1, 2, 3, 4, 5];
    let arr_slice = &arr[2..4];
    println!("slice = {:?}", arr_slice);
}
*/

//Strings

fn main(){

    //String Syntax
    let mut s = String::from("hello string");
    s.push_str(",world");
    println!("s = {s}");


    //&str Syntax
    let s = "Hello &str, world";
    println!("s = {s}");
}