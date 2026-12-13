use std::fs;
use std::collections::HashMap;
use std::cmp::Reverse;

fn main() {
    
    let numbers: String = fs::read_to_string("./inputs/puzzle_input.txt").expect("error reading numbers");
    let split_numbers = numbers.split("\n");

    let mut int_numbers = Vec::new();

    for i in split_numbers {
        let integer = i.parse::<u32>().unwrap();
        int_numbers.push(integer);
    }

    let mut hashed_numbers = HashMap::new();
    for i in int_numbers {
        
        //Om värdet finns, då ska vi räkna upp
        if hashed_numbers.contains_key(&i) { 
            if let Some(x) = hashed_numbers.get_mut(&i) {
                *x = &*x+1;
            }
        }
        //Om det inte finns så ska vi lägga in värdet med count = 1
        else {
            hashed_numbers.insert(i, 1);
        }
    }

    let mut numbers_and_counts = Vec::new();

    for (k, v) in hashed_numbers.drain() {
        numbers_and_counts.push((k, v));
    }

    numbers_and_counts.sort_by_key(|(_k, v)| Reverse(*v));

    let mut value = 1;
    for (k, _v) in numbers_and_counts.into_iter().take(3) {
        value = value*k;
    }
    println!("Result: {:?}", value);
    
}