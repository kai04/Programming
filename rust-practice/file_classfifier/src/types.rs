/// Classified records sent from workers to the writer thread.
#[derive(Debug)]
pub enum WriterMessage {
    Integer(Vec<String>),
    Float(Vec<String>),
    Alphabet(Vec<String>),
    AlphaNumeric(Vec<String>),
}
