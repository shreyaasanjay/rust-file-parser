use std::collections::HashMap;


fn main() {
    //create an empty hashmap called position where the keys are strings and the values are a mutable list
    let mut positions: HashMap<String, Vec<usize>>=HashMap::new();


    let filename = std::env::args().nth(1).expect("please enter a filename");
    let contents = std::fs::read_to_string(filename).expect("couldnt read the file");
    let mut start_position = 0;
    let mut word = String::new();

    //iterate through the characters in the text and seperate by words and store each word with 
    //the position of the first letter in the hashmap
    for (position, char)  in contents.chars().enumerate(){
    //since rust doesn't have an isspace() function, and is_whitespace and is_ascii_whitespace
    //both miss cases of whitespace mentioned in the assignment, i created a function to detect whitespace
        let is_whitespace = matches!(char, ' ' | '\t' | '\n' | '\r' | '\x0B' | '\x0C');

        //if char is not a whitespace and last char was a space, then store the new start_position
        if word.is_empty() && !is_whitespace{
            start_position = position;
        }
        //the word ended; add the word and start_position to the hashmap and reset word
        if is_whitespace && !word.is_empty() {
            positions.entry(word.clone()).or_default().push(start_position);
            word.clear();
        }
        //if char is not a space, add it to the word
        if !is_whitespace {
            word.push(char)
        }

    }
    //add last word to the hashmap if it is not empty
    if !word.is_empty() {
        positions.entry(word.clone()).or_default().push(start_position);
    }

    //since we cant sort hashmaps in rust, convert the hashmap to a list and sort list
    let mut sorted_entries: Vec<_> = positions.iter().collect();
    sorted_entries.sort_by(|a,b| a.0.cmp(b.0));

    //for each word in the list, print the word and its position
    for (word, position) in sorted_entries {
        print!("{word}");
        for number in position {
            print!(" {number}");
        }
        println!();
    }
    
}
