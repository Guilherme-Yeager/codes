impl Solution {
    pub fn fizz_buzz(n: i32) -> Vec<String> {
        let mut answer: Vec<String> = Vec::new();
        let mut is_divible_3: bool;
        let mut is_divible_5: bool;
        for i in 1..=n {
            is_divible_3 = i % 3 == 0;
            is_divible_5 = i % 5 == 0;

            if is_divible_3 && is_divible_5 {
                answer.push(String::from("FizzBuzz"));
            } else if is_divible_3 {
                answer.push(String::from("Fizz"));
            } else if is_divible_5 {
                answer.push(String::from("Buzz"));
            } else {
                answer.push(i.to_string());
            }
        }

        answer
    }
}
