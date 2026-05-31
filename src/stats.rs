use crate::parser::{LogParser, LogEntry};
use std::collections::HashMap;

pub fn generate_stats(filepath: &str) {
    let parser = LogParser::new();
    let entries = parser.parse_file(filepath);
    
    println!("Log Statistics");
    println!("==============");
    
    println!("\nTotal entries: {}", entries.len());
    
    let level_stats = calculate_level_stats(&entries);
    println!("\nLevel distribution:");
    for (level, count) in level_stats.iter() {
        let percentage = (*count as f64 / entries.len() as f64) * 100.0;
        println!("  {}: {} ({:.2}%)", level, count, percentage);
    }
    
    let hourly_stats = calculate_hourly_stats(&entries);
    println!("\nHourly distribution:");
    for (hour, count) in hourly_stats.iter() {
        println!("  Hour {}: {}", hour, count);
    }
    
    let message_lengths = calculate_message_lengths(&entries);
    println!("\nMessage length stats:");
    println!("  Average: {:.2}", message_lengths.0);
    println!("  Min: {}", message_lengths.1);
    println!("  Max: {}", message_lengths.2);
}

fn calculate_level_stats(entries: &[LogEntry]) -> HashMap<String, usize> {
    let mut stats = HashMap::new();
    
    for entry in entries {
        *stats.entry(entry.level.clone()).or_insert(0) += 1;
    }
    
    stats
}

fn calculate_hourly_stats(entries: &[LogEntry]) -> HashMap<u32, usize> {
    let mut stats = HashMap::new();
    
    for entry in entries {
        if let Some(hour) = extract_hour(&entry.timestamp) {
            *stats.entry(hour).or_insert(0) += 1;
        }
    }
    
    stats
}

fn extract_hour(timestamp: &str) -> Option<u32> {
    let parts: Vec<&str> = timestamp.split('T').collect();
    if parts.len() < 2 {
        return None;
    }
    
    let time_parts: Vec<&str> = parts[1].split(':').collect();
    time_parts.first()?.parse().ok()
}

fn calculate_message_lengths(entries: &[LogEntry]) -> (f64, usize, usize) {
    let lengths: Vec<usize> = entries.iter().map(|e| e.message.len()).collect();
    
    let sum: usize = lengths.iter().sum();
    let avg = sum as f64 / lengths.len() as f64;
    let min = *lengths.iter().min().unwrap_or(&0);
    let max = *lengths.iter().max().unwrap_or(&0);
    
    (avg, min, max)
}

pub fn calculate_error_rate(entries: &[LogEntry]) -> f64 {
    let error_count = entries.iter().filter(|e| e.level == "ERROR").count();
    (error_count as f64 / entries.len() as f64) * 100.0
}

pub fn find_most_common_messages(entries: &[LogEntry], limit: usize) -> Vec<(String, usize)> {
    let mut counts = HashMap::new();
    
    for entry in entries {
        *counts.entry(entry.message.clone()).or_insert(0) += 1;
    }
    
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    
    sorted.into_iter().take(limit).collect()
}