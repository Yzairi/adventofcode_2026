use std::println;
// r','o','y','g','b','v'
fn main() {
    let _input1 = "roygbv";
    let _input2 = "vbgyor";
    let _input3 = "vvvvvv";
    calculate_dist(_input1);
}
fn calculate_dist(input: &str) {
    let mut _somme: i32 = 0;
    let _pattern: [char; 12] = [ 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v','r'];
    for i in 0..input.len() {
        // println!("{}", input[i]);
    // println!("{}", _somme);
    }
}
