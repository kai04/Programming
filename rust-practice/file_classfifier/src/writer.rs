use std::fs::{create_dir_all, File};
use std::io::{self, BufWriter, Write};
use std::sync::mpsc::Receiver;
use std::thread;

use crate::types::WriterMessage;

pub struct Writer {
    output_directory: String,
}

impl Writer {
    pub fn new(output_directory: String) -> Self {
        Self { output_directory }
    }

    pub fn start(
        self,
        receiver: Receiver<WriterMessage>,
    ) -> thread::JoinHandle<io::Result<()>> {
        thread::spawn(move || {
            create_dir_all(&self.output_directory)?;

            let mut integer_writer =
                BufWriter::new(File::create(format!(
                    "{}/integer.txt",
                    self.output_directory
                ))?);

            let mut float_writer = BufWriter::new(File::create(format!(
                "{}/float.txt",
                self.output_directory
            ))?);

            let mut alphabets_writer = BufWriter::new(File::create(format!(
                "{}/alphabets.txt",
                self.output_directory
            ))?);

            let mut alphanumeric_writer = BufWriter::new(File::create(format!(
                "{}/alphanumeric.txt",
                self.output_directory
            ))?);

            while let Ok(message) = receiver.recv() {
                match message {
                    WriterMessage::Integer(records) => {
                        write_records(&mut integer_writer, records)?;
                    }
                    WriterMessage::Float(records) => {
                        write_records(&mut float_writer, records)?;
                    }
                    WriterMessage::Alphabet(records) => {
                        write_records(&mut alphabets_writer, records)?;
                    }
                    WriterMessage::AlphaNumeric(records) => {
                        write_records(&mut alphanumeric_writer, records)?;
                    }
                }
            }

            integer_writer.flush()?;
            float_writer.flush()?;
            alphabets_writer.flush()?;
            alphanumeric_writer.flush()?;

            println!("Writer thread exited.");

            Ok(())
        })
    }
}

fn write_records(writer: &mut dyn Write, records: Vec<String>) -> io::Result<()> {
    for record in records {
        writer.write_all(record.as_bytes())?;
        writer.write_all(b"\n")?;
    }
    Ok(())
}
