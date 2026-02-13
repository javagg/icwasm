#[allow(warnings)]
mod bindings;

use bindings::{
    exports::little::component::math,
};

struct MyMath;

impl math::Guest for MyMath {
    fn add(a: f64, b: f64) -> f64 {
        a + b
    }
}

bindings::export!(MyMath with_types_in bindings);
