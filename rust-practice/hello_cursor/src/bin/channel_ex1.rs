use std::{sync::mpsc, thread};

fn main(){
let (tx, rx) = mpsc::channel();
let mut th_handlers = vec![];
// Producer threads
for i in 1..10 {
    let tx_clone = tx.clone();
    let handle = thread::spawn(move || {

        match tx_clone.send(i) {

            Ok(_) => println!("Sent {}", i),

            Err(e) => println!("Send Error: {:?}", e),
        }
        std::thread::sleep(std::time::Duration::from_secs(2));

    });
    th_handlers.push(handle);
}
// Drop the original sender.
drop(tx);
// Single consumer thread
let consumer = thread::spawn(move || {

    while let Ok(value) = rx.recv() {

        println!("Received {}", value);

    }
    println!("Channel closed.");
});

th_handlers.push(consumer);

// Wait for all threads
for h in th_handlers {
    h.join().unwrap();
}
}