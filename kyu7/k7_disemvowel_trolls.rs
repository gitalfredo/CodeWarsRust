pub fn disemvowel(s: &str) -> String {
    let vowels: Vec<char> = "aeiouAEIOU".chars().collect();
    s.chars().filter(|e| !vowels.contains(&e)).collect()
}