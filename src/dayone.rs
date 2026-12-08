use std::collections::HashMap;
use std::io::{BufReader, BufRead};
use std::fs::File;

pub fn dayone(input : String) {
    let in_file = File::open(input.trim().to_string()).unwrap();
    let reader = BufReader::new(in_file);

    let lines: Vec<_> = reader.lines().collect();
    
    let mut gizmos: HashMap<i32,i32> = HashMap::<i32,i32>::new();

    for line in lines.into_iter() {
        let temp: String = line.unwrap().trim().to_string();
        if temp.is_empty() { continue };
        let entry = gizmos.entry(temp.parse::<i32>().unwrap()).or_insert(0);
        *entry += 1;
    }

    let mut sorted_gizmos: Vec<_> = gizmos.keys().copied().collect();
    sorted_gizmos.sort_unstable_by(|a,b| gizmos.get(b).unwrap().cmp(gizmos.get(a).unwrap()));

    let mut result = 1;
    let mut result_pt2 = 1;

    // assuming gizmos is at least 3 numbers
    for i in 0..3 {
        println!("most common number: {}",sorted_gizmos[i]);
        result *= sorted_gizmos[i];
    }

    for i in sorted_gizmos.len()-3..sorted_gizmos.len() {
        println!("least common number: {}",sorted_gizmos[i]);
        result_pt2 *= sorted_gizmos[i];
    }

    println!("Day one pt1: {}", result);
    println!("Day one pt2: {}", result_pt2);
}
