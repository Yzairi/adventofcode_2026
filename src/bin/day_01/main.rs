use std::collections::HashMap;
use std::{fs};

// https://adventofcode.com/2026/day/1

fn main() {
    let contents = fs::read_to_string("src/bin/day_01/data.txt")
        .expect("Should have been able to read the file");

    let input: Vec<u32> = contents
        .lines()
        .map(|line| line.parse::<u32>())
        .collect::<Result<Vec<u32>, _>>()
        .expect("Chaque ligne doit contenir un nombre valide");

    let mut _dict: HashMap<u32, u32> = HashMap::new();

    for i in input{
        if !_dict.contains_key(&i){
            _dict.insert(i, 1);
        }
        else if let Some(value) = _dict.get_mut(&i) {
            *value += 1;
        }
    }
    let mut _top_3 = ((0,0),(0,0),(0,0));

    for i in _dict{
        if i.1 >_top_3.0.1{
            _top_3.2.0 = _top_3.1.0;
            _top_3.2.1 = _top_3.1.1;
            
            _top_3.1.0 = _top_3.0.0;
            _top_3.1.1 = _top_3.0.1;
            
            _top_3.0.0 = i.0;
            _top_3.0.1 = i.1;
            continue;
        }
        if i.1 >_top_3.1.1{
            _top_3.2.0 = _top_3.1.0;
            _top_3.2.1 = _top_3.1.1;
            
            _top_3.1.0 = i.0;
            _top_3.1.1 = i.1;
            continue;
        }
        if i.1 >_top_3.2.1{
            _top_3.2.0 = i.0;
            _top_3.2.1 = i.1;
        }
    }

    let (top1,top2,top3) = _top_3;
    println!("{} ",top1.0 *top2.0 * top3.0);
}
