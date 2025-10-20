use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct BenchmarkEntry {
    pub storage: u64,
    pub max_relative_norm2: f64,
    pub time: f64,
    pub repetitions: u64,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct RawBenchmarkEntry {
    #[serde(flatten)]
    pub data: Option<BenchmarkEntry>,
    pub completed: bool,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct BenchmarkProblem {
    pub rows: u64,
    pub cols: u64,
    pub nonzeros: u64,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct BenchmarkFile {
    pub filename: String,
    pub problem: BenchmarkProblem,
    pub spmv: HashMap<String, RawBenchmarkEntry>,
}

#[derive(Debug, Clone)]
pub struct ProcessedBenchmarkEntry {
    pub input_id: usize,
    pub flops: u64,
    pub flops_per_second: f64,
    pub input: BenchmarkProblem,
    pub data: BenchmarkEntry,
}

#[derive(Debug, Clone)]
pub struct ProcessedBenchmarkData {
    pub inputs: Vec<(String, BenchmarkProblem)>,
    pub data: HashMap<String, Vec<ProcessedBenchmarkEntry>>,
}

pub fn process_benchmark_data(input: Vec<BenchmarkFile>) -> ProcessedBenchmarkData {
    let mut data = HashMap::new();
    let mut inputs = Vec::new();
    for file in input {
        let id = inputs.len();
        inputs.push((file.filename, file.problem.clone()));
        for (key, value) in file.spmv {
            if let Some(entry) = value.data {
                let processed = ProcessedBenchmarkEntry {
                    input_id: id,
                    flops: file.problem.nonzeros,
                    flops_per_second: file.problem.nonzeros as f64 / entry.time,
                    input: file.problem.clone(),
                    data: entry,
                };
                data.entry(key).or_insert_with(Vec::new).push(processed);
            }
        }
    }
    ProcessedBenchmarkData { inputs, data }
}
