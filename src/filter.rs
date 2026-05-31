use crate::parser::{LogParser, LogEntry};

pub fn filter(filepath: &str) {
    let parser = LogParser::new();
    let entries = parser.parse_file(filepath);
    
    println!("Filtering log entries...");
    
    let errors = filter_by_level(&entries, "ERROR");
    println!("\nERROR entries: {}", errors.len());
    for entry in errors.iter().take(10) {
        println!("[{}] {}", entry.timestamp, entry.message);
    }
    
    let warnings = filter_by_level(&entries, "WARN");
    println!("\nWARN entries: {}", warnings.len());
    for entry in warnings.iter().take(10) {
        println!("[{}] {}", entry.timestamp, entry.message);
    }
}

pub fn filter_by_level(entries: &[LogEntry], level: &str) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|e| e.level == level)
        .cloned()
        .collect()
}

pub fn filter_by_pattern(entries: &[LogEntry], pattern: &str) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|e| e.message.contains(pattern))
        .cloned()
        .collect()
}

pub fn filter_by_time_range(entries: &[LogEntry], start: &str, end: &str) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|e| e.timestamp >= start && e.timestamp <= end)
        .cloned()
        .collect()
}

pub fn exclude_pattern(entries: &[LogEntry], pattern: &str) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|e| !e.message.contains(pattern))
        .cloned()
        .collect()
}

pub fn filter_unique(entries: &[LogEntry]) -> Vec<LogEntry> {
    let mut seen = std::collections::HashSet::new();
    let mut unique = Vec::new();
    
    for entry in entries {
        if seen.insert(entry.message.clone()) {
            unique.push(entry.clone());
        }
    }
    
    unique
}