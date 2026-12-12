use std::sync::{mpsc::Receiver, Arc, Mutex};
use std::thread;

use crate::classifier::{classify, RecordType};
use crate::types::WriterMessage;

pub struct Worker {
    id: usize,
    flush_size: usize,
}

impl Worker {
    pub fn new(id: usize, flush_size: usize) -> Self {
        Self { id, flush_size }
    }

    pub fn start(
        self,
        receiver: Arc<Mutex<Receiver<Vec<String>>>>,
        writer_sender: std::sync::mpsc::SyncSender<WriterMessage>,
    ) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            let mut integers = Vec::with_capacity(self.flush_size);
            let mut floats = Vec::with_capacity(self.flush_size);
            let mut alphabets = Vec::with_capacity(self.flush_size);
            let mut alphanumerics = Vec::with_capacity(self.flush_size);

            loop {
                let batch = {
                    let receiver = receiver.lock().expect("work receiver lock poisoned");
                    match receiver.recv() {
                        Ok(batch) => batch,
                        Err(_) => break,
                    }
                };

                for line in batch {
                    match classify(&line) {
                        RecordType::Integer => {
                            integers.push(line);
                            if integers.len() >= self.flush_size {
                                writer_sender
                                    .send(WriterMessage::Integer(integers))
                                    .expect("writer disconnected");
                                integers = Vec::with_capacity(self.flush_size);
                            }
                        }
                        RecordType::Float => {
                            floats.push(line);
                            if floats.len() >= self.flush_size {
                                writer_sender
                                    .send(WriterMessage::Float(floats))
                                    .expect("writer disconnected");
                                floats = Vec::with_capacity(self.flush_size);
                            }
                        }
                        RecordType::Alphabet => {
                            alphabets.push(line);
                            if alphabets.len() >= self.flush_size {
                                writer_sender
                                    .send(WriterMessage::Alphabet(alphabets))
                                    .expect("writer disconnected");
                                alphabets = Vec::with_capacity(self.flush_size);
                            }
                        }
                        RecordType::AlphaNumeric => {
                            alphanumerics.push(line);
                            if alphanumerics.len() >= self.flush_size {
                                writer_sender
                                    .send(WriterMessage::AlphaNumeric(alphanumerics))
                                    .expect("writer disconnected");
                                alphanumerics = Vec::with_capacity(self.flush_size);
                            }
                        }
                    }
                }
            }

            if !integers.is_empty() {
                writer_sender
                    .send(WriterMessage::Integer(integers))
                    .expect("writer disconnected");
            }

            if !floats.is_empty() {
                writer_sender
                    .send(WriterMessage::Float(floats))
                    .expect("writer disconnected");
            }

            if !alphabets.is_empty() {
                writer_sender
                    .send(WriterMessage::Alphabet(alphabets))
                    .expect("writer disconnected");
            }

            if !alphanumerics.is_empty() {
                writer_sender
                    .send(WriterMessage::AlphaNumeric(alphanumerics))
                    .expect("writer disconnected");
            }

            println!("Worker {} exited.", self.id);
        })
    }
}
