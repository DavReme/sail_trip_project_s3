#[allow(unused)]
fn main() {
    let number: i32 = 1_337;
    let number_i16: i16 = number as i16;
    let number_float = 40.376468451_f32;

    println!("Value: {number_float:.3}");

    let mut with_milk: bool = true;
    let mut with_sugar: bool = true;
    let mut my_type_of_coffe: bool = with_milk && with_sugar;
/*
    if (with_milk && with_sugar == true) {
        my_type_of_coffe = true;
    }
*/
    let mut is_acceptable_coffe: bool = with_milk || with_sugar;
/*
    if (with_milk || with_sugar == true) {
        is_acceptable_coffe = true;
    }
*/
    let array: [u8; 4] = [16, 72, 255, 0];
    dbg!(array);
    
    let tuple: (i16, f32, bool, [u8; 4]) =
    (number_i16, number_float, my_type_of_coffe, array);

    dbg!(tuple);
}
