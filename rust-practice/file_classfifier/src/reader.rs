use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::sync::mpsc::SyncSender;

/// Reads the input file in batches and sends them to worker threads.
///
/// Responsibilities:
///     - Open the file
///     - Read line-by-line using BufReader
///     - Group lines into batches
///     - Send batches through the channel
///
/// Never performs classification.
pub struct Reader {
    input_file: String,
    batch_size: usize,
}

impl Reader {
    /// Create a new Reader.
    pub fn new(input_file: String, batch_size: usize) -> Self {
        Self {
            input_file,
            batch_size,
        }
    }

    /// Stream the file and send batches to workers.
    pub fn run(
        &self,
        sender: SyncSender<Vec<String>>,
    ) -> io::Result<()> {

        let file = File::open(&self.input_file)?;

        let reader = BufReader::new(file);

        let mut batch: Vec<String> =
            Vec::with_capacity(self.batch_size);

        for line in reader.lines() {

            let line = line?;

            batch.push(line);

            if batch.len() == self.batch_size {

                sender
                    .send(batch)
                    .expect("Worker threads disconnected");

                batch =
                    Vec::with_capacity(self.batch_size);
            }
        }

        // Send remaining records.
        if !batch.is_empty() {
            sender
                .send(batch)
                .expect("Worker threads disconnected");
        }

        Ok(())
    }
}