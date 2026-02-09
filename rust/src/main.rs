mod stringansstr;
mod tuple_and_array;
mod var_and_type_revise;
use stringansstr::stringansstr;
use tuple_and_array::tuple_and_array;
use var_and_type_revise::var_and_type_revise;
fn main() {
    println!("Hello, world!");
    var_and_type_revise();
    tuple_and_array();
    stringansstr();
}
