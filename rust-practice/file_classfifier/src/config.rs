use std::thread;

#[derive(Debug, Clone)]
pub struct Config {

    /// Input file
    pub input_file: String,

    /// Output directory
    pub output_directory: String,

    /// Number of records sent by Reader
    pub batch_size: usize,

    /// Number of records accumulated by Worker
    pub flush_size: usize,

    /// Number of worker threads
    pub worker_threads: usize,

    /// Channel capacity
    pub channel_capacity: usize,
}

impl Default for Config {

    fn default() -> Self {

        Self {

            input_file: "data.txt".to_string(),

            output_directory: "output".to_string(),

            batch_size: 10000,

            flush_size: 5000,

            worker_threads:
                thread::available_parallelism()
                    .unwrap()
                    .get(),

            channel_capacity: 32,
        }
    }
}