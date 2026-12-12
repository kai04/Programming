/*
Q1. Why doesn't this compile?

Because

String

does not implement Copy.

Assignment performs a move.

Ownership transfers from

s1

↓

String

to

s2

↓

String

After the move,

s1

↓

Invalid

Using it becomes illegal.

Compiler error

borrow of moved value: s1
Q2. What is actually moved?

This is one of the most misunderstood concepts.

Many people think

Entire String

↓

Heap copied

Wrong.

The heap data is NOT copied.

Only the stack metadata moves.

A Rust String is internally

struct String {

    ptr

    len

    capacity
}

So the move transfers

Pointer

Length

Capacity

Not

H
e
l
l
o
Memory Layout Before Move
Stack

+-------------------------+
| s1                      |
| ptr --------------------+--------------------+
| len = 5                 |                    |
| cap = 5                 |                    |
+-------------------------+                    |
                                               |
                                               |
Heap                                           |
                                               |
+---+---+---+---+---+                          |
| H | e | l | l | o |<-------------------------+
+---+---+---+---+---+

Owner

s1
After
let s2 = s1;

Many beginners imagine this

s1

↓

Heap

↑

s2

That would be terrible.

Both variables would free memory.

Instead Rust performs

Stack Move

Memory becomes

Stack

+-------------------------+
| s2                      |
| ptr --------------------+--------------------+
| len = 5                 |                    |
| cap = 5                 |                    |
+-------------------------+                    |
                                               |
Heap                                           |
                                               |
+---+---+---+---+---+                          |
| H | e | l | l | o |<-------------------------+
+---+---+---+---+---+

s1 becomes logically invalid. The compiler prevents you from using it after the move.

Q3. What stays on the stack?

The stack always stores the String header:

Pointer

Length

Capacity

The actual characters stay on the heap.

So after the move:

Stack

s2

Pointer

Length

Capacity

Heap

Hello

The heap allocation never moved.

Why doesn't Rust simply copy the heap?

Imagine

1 GB String

If every assignment copied

1 GB

Assignments would become extremely expensive.

Rust therefore chooses

Move

O(1)

instead of

Deep Copy

O(n)

If you really want another independent copy, you explicitly ask for it:

let s2 = s1.clone();

Now Rust allocates a second heap buffer and copies the characters.

This will work:
fn main() {
    let s1 = String::from("Hello");

    let s2 = s1.clone();

    println!("{}", s1);
}
*/
fn main() {
    let s1 = String::from("Hello");
    let s2 = s1;

    println!("{}", s1);
}