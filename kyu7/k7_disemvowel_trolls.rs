pub fn disemvowel(s: &str) -> String {
    let vowels = vec!['a','e','i','o','u'];
    s.chars().filter(|e| !vowels.contains(&e)).collect()
}