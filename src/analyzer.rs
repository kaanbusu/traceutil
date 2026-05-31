use crate::parser::{LogParser, LogEntry};
use std::collections::HashMap;

pub fn analyze(filepath: &str) {
    let parser = LogParser::new();
    let entries = parser.parse_file(filepath);
    
    println!("Log Analysis Report");
    println!("==================");
    println!("Total entries: {}", entries.len());
    
    let level_counts = count_by_level(&entries);
    println!("\nEntries by level:");
    for (level, count) in level_counts.iter() {
        println!("  {}: {}", level, count);
    }
    
    let errors = find_errors(&entries);
    if !errors.is_empty() {
        println!("\nError entries: {}", errors.len());
        println!("\nSample errors:");
        for error in errors.iter().take(5) {
            println!("  [{}] {}", error.timestamp, error.message);
        }
    }
    
    let patterns = detect_patterns(&entries);
    if !patterns.is_empty() {
        println!("\nDetected patterns:");
        for (pattern, count) in patterns.iter().take(10) {
            println!("  {}: {} occurrences", pattern, count);
        }
    }
}

fn count_by_level(entries: &[LogEntry]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    
    for entry in entries {
        *counts.entry(entry.level.clone()).or_insert(0) += 1;
    }
    
    counts
}

fn find_errors(entries: &[LogEntry]) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|e| e.level == "ERROR" || e.level == "FATAL")
        .cloned()
        .collect()
}

fn detect_patterns(entries: &[LogEntry]) -> HashMap<String, usize> {
    let mut patterns = HashMap::new();
    
    for entry in entries {
        let words: Vec<&str> = entry.message.split_whitespace().collect();
        if words.len() >= 3 {
            let pattern = words[..3].join(" ");
            *patterns.entry(pattern).or_insert(0) += 1;
        }
    }
    
    let mut sorted: Vec<_> = patterns.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    
    sorted.into_iter().take(10).collect()
}

pub fn analyze_time_range(entries: &[LogEntry], start: &str, end: &str) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|e| e.timestamp >= start && e.timestamp <= end)
        .cloned()
        .collect()
}

pub fn find_anomalies(entries: &[LogEntry]) -> Vec<LogEntry> {
    let mut anomalies = Vec::new();
    
    for entry in entries {
        if entry.message.contains("exception")
            || entry.message.contains("panic")
            || entry.message.contains("crash")
            || entry.message.contains("timeout")
        {
            anomalies.push(entry.clone());
        }
    }
    
    anomalies
}