pub fn score(query: &str, candidate: &str) -> Option<i32> {
    let query = query.to_lowercase();
    let candidate = candidate.to_lowercase();

    let mut letters = query.chars(); // 1. get the letters of the query
    let mut waiting_for = letters.next(); // 2. take the first one: this is what im waiting for
    for c in candidate.chars() {
        // 3. go through each letter of the candidate
        if Some(c) == waiting_for {
            waiting_for = letters.next();
        }
    }
    if waiting_for.is_none() { Some(0) } else { None } // nothing left to wait for? Some(0). Otherwise None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_letters_in_order() {
        assert!(score("ff", "firefox").is_some());
    }

    #[test]
    fn rejects_letters_out_of_order() {
        assert!(score("xf", "firefox").is_none());
    }

    #[test]
    fn ignores_upper_and_lower_case() {
        assert!(score("ff", "Firefox").is_some());
    }
}
