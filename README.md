Build Instructions:

cargo build --release
./target/release/parser sample.txt

where "sample.txt" is the name of the text file



Explanation of Approach:

The program reads the file into a string and scans it one character at a time using .chars().enumerate(). When it encounters the first character of a word, it saves that position as start_position. When it encounters any of the six whitespace characters listed in the assignment, it adds the completed word and its starting position to a hash map and clears the word. The final word is then added to the hashmap even if the file ends without whitespace.

The hash map stores each unique word with a list of its starting positions. The program then converts the hashmap to a list to sort it in alphabetical order and then prints out each word with its positions. The worst case time complexity of this program is O(NlogN) where N is the number of words in the list since the worst case time complexity for sorting N unique orders is O(NlogN) and then we process all N words into the hashmap which takes O(N) and O(N + NlogN) simplifies to O(NlogN)

Memory limitation:
I used read_to_string to load the entire input file and stores every word's starting positions in memory. It requires enough memory for both the input and the word index. Therefore, files that exceed that available memory will not run. 

AI Usage:
No AI was used to complete this assignment.