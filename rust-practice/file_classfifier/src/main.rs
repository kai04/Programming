mod classifier;
mod config;
mod reader;
mod types;
mod worker;
mod writer;

use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::thread;

use config::Config;
use reader::Reader;
use worker::Worker;
use writer::Writer;

fn main() {
    if let Err(error) = run(Config::default()) {
        eprintln!("file classifier failed: {error}");
        std::process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let (work_sender, work_receiver) = sync_channel(config.channel_capacity);
    let (writer_sender, writer_receiver) = sync_channel(config.channel_capacity);

    let writer_handle = Writer::new(config.output_directory.clone()).start(writer_receiver);

    let shared_work_receiver = Arc::new(Mutex::new(work_receiver));

    let mut worker_handles = Vec::with_capacity(config.worker_threads);
    for id in 0..config.worker_threads {
        let receiver = Arc::clone(&shared_work_receiver);
        let writer_sender = writer_sender.clone();
        let worker = Worker::new(id, config.flush_size);
        worker_handles.push(worker.start(receiver, writer_sender));
    }

    drop(writer_sender);

    let reader = Reader::new(config.input_file, config.batch_size);
    let reader_handle = thread::spawn(move || reader.run(work_sender));

    reader_handle.join().expect("reader thread panicked")?;

    for handle in worker_handles {
        handle.join().expect("worker thread panicked");
    }

    writer_handle
        .join()
        .expect("writer thread panicked")?;

    Ok(())
}
