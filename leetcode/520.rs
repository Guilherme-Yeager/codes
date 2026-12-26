impl Solution {
    pub fn detect_capital_use(word: String) -> bool {
        let all_lower: bool = word == word.to_lowercase();
        let all_upper: bool = word == word.to_uppercase();

        if all_lower || all_upper {
            return true;
        }

        let letters : Vec<char> = word.chars().collect();
        let first_letter: String = letters[0].to_uppercase().to_string();
        let others_letters: String = letters[1..].iter().collect();
        let result: String = first_letter + &others_letters.to_lowercase();
        let first_upper_others_lower: bool = word == result;

        first_upper_others_lower
    }
}