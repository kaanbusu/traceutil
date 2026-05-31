use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
    pub source: Option<String>,
}

pub struct LogParser {
    pattern: Regex,
}

impl LogParser {
    pub fn new() -> Self {
        let pattern = Regex::new(
            r"(?P<timestamp>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2})\s+(?P<level>\w+)\s+(?P<message>.*)"
        ).unwrap();
        
        LogParser { pattern }
    }
    
    pub fn parse_line(&self, line: &str) -> Option<LogEntry> {
        self.pattern.captures(line).map(|caps| {
            LogEntry {
                timestamp: caps.name("timestamp").unwrap().as_str().to_string(),
                level: caps.name("level").unwrap().as_str().to_string(),
                message: caps.name("message").unwrap().as_str().to_string(),
                source: None,
            }
        })
    }
    
    pub fn parse_file(&self, filepath: &str) -> Vec<LogEntry> {
        let file = File::open(filepath).expect("Failed to open file");
        let reader = BufReader::new(file);
        
        reader
            .lines()
            .filter_map(|line| line.ok())
            .filter_map(|line| self.parse_line(&line))
            .collect()
    }
}

impl Default for LogParser {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_timestamp(timestamp: &str) -> Option<i64> {
    timestamp.parse().ok()
}

pub fn extract_error_code(message: &str) -> Option<String> {
    let re = Regex::new(r"error\s+(\d+)").ok()?;
    re.captures(message)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
}