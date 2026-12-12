mod mythread;
mod myscope;
mod channel_ex2;

fn main() {
    // println!("Some processing on main thread...");
    // mythread::test_mythread();
    // println!("Some processing on spawn thread starting...");
    // let x = mythread::spawn_thread();
    // println!("Final data after process:{}", x);
    // myscope::test_myscope_experiment();
    channel_ex2::test_channel_experiment2();
}
