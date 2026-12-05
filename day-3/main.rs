use std::fs;
use std::collections::HashMap;
use std::collections::VecDeque;

fn main() {
    //läs in filen
    //vill räkna då två träd på två olika rader har dom på samma positioner

    let forest = fs::read_to_string("./test_input.txt").expect("Error reading file to string");
    let rows_of_forest = forest.split("\n");

    let mut number_of_squares: u32 = 0;

    type Point = (u32, u32);

    let mut coordinates: Vec<Point> = Vec::new();

    //loopa y-led
    for (i, row) in rows_of_forest.enumerate() {

        let mut coordinate: Point = (i as u32, 0);

        for (i, point) in row.chars().enumerate() {
            if point == '#' {
                //Spara ner rad och position.
                coordinate.1 = i as u32;
                coordinates.push(coordinate);
            }
        }
    }

    coordinates.sort_by_key(|k| k.0);

    type Points = Vec<Point>;

    let mut pairs_per_row: HashMap<u32, Points> = HashMap::new();
    let mut row_pairs: Points = Points::new();

    for coordinate in coordinates {
    }
    println!("{:?}", row_pairs);
    println!("{:?}",squares);
}