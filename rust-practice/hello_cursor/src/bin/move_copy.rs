/*
Q1. Why does this compile?
Short Answer

Because i32 implements the Copy trait.

Assignment copies the value instead of transferring ownership.

What is Copy?

Some types are so small that copying them is cheaper than moving ownership.

Examples:

i8
i16
i32
i64
u32
u64
bool
char
f32
f64

These all implement Copy.

Memory Layout

Before assignment

Stack

+---------+
| x = 10  |
+---------+

After

let y = x;

Memory becomes

Stack

+---------+
| x = 10  |
+---------+

+---------+
| y = 10  |
+---------+

Notice

There are two completely independent integers.

No heap allocation.

No pointers.

Ownership

Ownership is not moved.

Both variables own their own copies.

Therefore

println!("{}", x);

is perfectly valid.

Output

10
Why Copy?

Suppose Rust moved ownership even for integers.

let x = 10;

let y = x;

println!("{}", x);

This would become illegal.

That would make programming extremely annoying.

Since copying 4 bytes is almost free, Rust simply duplicates the value.

*/

fn main() {
    let x = 10;
    let y = x;

    println!("{}", x);
}