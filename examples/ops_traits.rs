//! Example showing how to use the pre-built SI system with num-traits support.

use uom::si::f32::*;
use uom::si::length::{centimeter, meter, ops::AddLength};

fn add_quantities<T>(a: T, b: T) -> T
where
    // Generic function that works with any quantity that implements the AddLength trait
    T: AddLength,
{
    a + b
}

fn main() {
    println!("=== UOM NumTraits Support Example ===\n");

    // Length operations
    println!("Length operations:");
    let l1 = Length::new::<meter>(15.0);
    let l2 = Length::new::<centimeter>(10.0);
    let total_length = add_quantities(l1, l2);

    println!(
        "  {} m + {} m = {} m",
        l1.get::<meter>(),
        l2.get::<meter>(),
        total_length.get::<meter>()
    );
}
