use std::thread::spawn;


pub fn test_mythread() {
    let mut x: i128 = 0;
    for i in 1..=500 {
        x += i;
    }
    println!("Value of x:{}", x)
}


pub fn spawn_thread()-> i128{
    let mytask = || {
        println!("Thread started .....");
        let mut x: i128 = 0;
        for i in 1..=500_000 {
            x += i;
        }
        println!("Thread completed .....");
        x
    };
    let thHandler = spawn(mytask);
    println!("Main thread waiting .....");
    let res = thHandler.join();
    println!("Final result:{:?}", res);
    return res.unwrap()
}