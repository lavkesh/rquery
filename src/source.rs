use crate::types::{RecordBatch, Schema};

pub trait Source {
    fn schema() -> Schema;
    fn scan(projection: Vec<String>) -> Vec<RecordBatch>;
}