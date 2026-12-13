use std::fs;
use std::collections::HashMap;
use std::cmp::Reverse;

fn convert_input_to_integer_vector(input: &str) -> Vec<u32> {
    
    let numbers: String = fs::read_to_string(input).expect("error reading numbers");
    let split_numbers = numbers.split("\n");
    
    let mut int_numbers = Vec::new();
    
    for i in split_numbers {
        let integer = i.parse::<u32>().unwrap();
        int_numbers.push(integer);
    }

    return int_numbers;
}

fn multiply_values_in_integer_tuple_vector(vector: &Vec<(u32,u32)>, take: usize) -> u32 {
    let mut value = 1;
    for (k, _v) in vector.clone().into_iter().take(take) {
        value = value*k;
    }

    return value;
}

fn main() {
    
    let numbers = convert_input_to_integer_vector("./inputs/puzzle_input.txt");

    let mut hashed_numbers = HashMap::new();
    for i in numbers {
        
        //If the value exsists, count up
        if hashed_numbers.contains_key(&i) { 
            if let Some(x) = hashed_numbers.get_mut(&i) {
                *x = &*x+1;
            }
        }
        //If not add the value to the hash map with value 1
        else {
            hashed_numbers.insert(i, 1);
        }
    }

    let mut numbers_and_counts = Vec::new();

    for (k, v) in hashed_numbers.drain() {
        numbers_and_counts.push((k, v));
    }

    // Sort the vector of tuples looking at the value in descending order
    numbers_and_counts.sort_by_key(|(_k, v)| Reverse(*v));

    // Multiply the top 3 numbers

    let value = multiply_values_in_integer_tuple_vector(&numbers_and_counts, 3);

    println!("Result part 1: {:?}", value);

    //Part 2
    //Sort the other way
    numbers_and_counts.sort_by_key(|(_k, v)| *v);
    let value = multiply_values_in_integer_tuple_vector(&numbers_and_counts, 3);
    
    println!("Result part 2: {:?}", value);

}