use std::collections::HashMap;

pub fn dayone(input : String) {
    let lines: Vec<_> = input.lines().collect();
    
    let mut gizmos: HashMap<i32,i32> = HashMap::<i32,i32>::new();

    for line in lines.iter() {
        let mut entry = gizmos.entry(line.parse().unwrap()).or_insert(0);
        *entry += 1;
    }

    let mut sorted_gizmos: Vec<_> = gizmos.keys().copied().collect();
    sorted_gizmos.sort_unstable_by(|a,b| gizmos.get(a).unwrap().cmp(gizmos.get(b).unwrap()));

    let mut result = 1;

    // assuming gizmos is at least 3 numbers
    for i in 0..3 {
        result *= sorted_gizmos[i];
    }

    println!("Day one: {}", result);
}
