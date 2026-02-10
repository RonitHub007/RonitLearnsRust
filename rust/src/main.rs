mod enum_learning;
mod stringansstr;
mod struct_learning;
mod tuple_and_array;
mod var_and_type_revise;
use enum_learning::enum_learning_revise;
use stringansstr::stringansstr;
use struct_learning::struct_learning_revise;
use tuple_and_array::tuple_and_array;
use var_and_type_revise::var_and_type_revise;
fn main() {
    println!("Hello, world!");
    var_and_type_revise();
    tuple_and_array();
    stringansstr();
    enum_learning_revise();
    struct_learning_revise();
}
