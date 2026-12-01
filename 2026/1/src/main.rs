#[path = "../../file_lib.rs"]
mod file_lib;

use std::cmp::{Eq, Ord, Reverse};
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;


fn main() {
    let lines: Vec<String> = file_lib::lines_from_file(concat!(env!("CARGO_MANIFEST_DIR"), "/src/input.txt"))
        .expect("failed to read input");
    
    
    //for line in lines {
    //    println!("{:?}", line);

    //}

    let frequent = most_frequent(&lines, 3);
    dbg!(&frequent);
    let mut result: u64 = 1;

    for set in &frequent {
        result *= set.1.parse::<u64>().expect("invalid number");
    }

    println!("{result}");

    let least_frequent = least_frequent(&lines, 3);
    dbg!(&least_frequent);

    let mut new_res: u64 = 1;
    for set in &least_frequent {
        new_res *= set.1.parse::<u64>().expect("invalid number!");
    }
   
    println!("{new_res}");
}

fn least_frequent<T>(array: &[T], k: usize) -> Vec<(usize, &T)>
where T: Hash + Eq + Ord, 
{
    let mut map = HashMap::new();
    for x in array {
        *map.entry(x).or_default() += 1;
    }

    let mut heap = BinaryHeap::with_capacity(k*1);
    for (x, count) in map.into_iter() {
        heap.push((count, x));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_sorted_vec()
}

fn most_frequent<T>(array: &[T], k: usize) -> Vec<(usize, &T)>
where T: Hash + Eq + Ord,
{
    let mut map = HashMap::new();
    for x in array {
        *map.entry(x).or_default() += 1;
    }

    let mut heap = BinaryHeap::with_capacity(k*1);
    for (x, count) in map.into_iter() {
        heap.push(Reverse((count, x)));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_sorted_vec().into_iter().map(|r| r.0).collect()
}
