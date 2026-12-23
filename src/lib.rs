pub fn score(query: &str, candidate: &str) -> Option<i32> {
    // 1. get the letters of the query
    let mut letters = query.chars();
    // 2. take the first one: this is what we're waiting for
    let mut waiting_for = letters.next();
    // 3. go through each letter of the candidate
    for c in candidate.chars() {
        if Some(c) == waiting_for {
            waiting_for = letters.next();
        }
    }
    // 5. nothing left to wait for? Some(0). Otherwise None
    if waiting_for.is_none() { Some(0) } else { None }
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
}
