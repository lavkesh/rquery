use std::fmt::Debug;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum DataType {
    Boolean,
    Float,
    String,
    Null,
}

#[derive(Clone, Debug)]
pub enum ScalarValue {
    Boolean(bool),
    Float(f64),
    String(String),
    Null,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    name: String,
    data_type: DataType,
    is_nullable: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Schema {
    fields: Vec<Field>,
}
impl Field {
    pub fn new(name: impl Into<String>, data_type: DataType, is_nullable: bool) -> Self {
        Self {
            name: name.into(),
            data_type,
            is_nullable,
        }
    }
}

impl Schema {
    pub fn new(fields: Vec<Field>) -> Self {
        Self { fields }
    }
}

pub trait ColumnVector: Send + Sync + Debug {
    fn get_type(&self) -> DataType;
    fn get_value(&self, index: usize) -> ScalarValue;
    fn get_size(&self) -> usize;
}

#[derive(Clone, Debug)]
pub struct RecordBatch {
    schema: Schema,
    columns: Vec<Arc<dyn ColumnVector>>,
}
impl RecordBatch {
    pub fn new(schema: Schema, columns: Vec<Arc<dyn ColumnVector>>) -> RecordBatch {
        RecordBatch { schema, columns }
    }
    pub fn row_cnt(&self) -> usize {
        self.columns.first().map(|c| c.get_size()).unwrap_or(0)
    }
    pub fn col_cnt(&self) -> usize {
        self.columns.len()
    }
    pub fn field(&self, index: usize) -> Option<Arc<dyn ColumnVector>> {
        self.columns.get(index).cloned()
    }
}

#[derive(Clone, Debug)]
pub struct LiteralColumn {
    data_type: DataType,
    value: ScalarValue,
    size: usize,
}

impl ColumnVector for LiteralColumn {
    fn get_type(&self) -> DataType {
        self.data_type.clone()
    }
    fn get_value(&self, _index: usize) -> ScalarValue {
        self.value.clone()
    }
    fn get_size(&self) -> usize {
        self.size
    }
}
