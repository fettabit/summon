pub fn score(query: &str, candidate: &str) -> Option<i32> {
    let query = query.to_lowercase();
    let candidate = candidate.to_lowercase();

    let mut letters = query.chars(); // 1. get the letters of the query
    let mut waiting_for = letters.next(); // 2. take the first one: this is what im waiting for

    let mut total = 0;
    // A. make a variable previous_matched that starts with false
    let mut previous_matched = false;
    for c in candidate.chars() {
        // 3. go through each letter of the candidate
        if Some(c) == waiting_for {
            waiting_for = letters.next();
            total += 1;
            // B. if previous_matched is true, add 1 more to total
            if previous_matched {
                total += 1;
            }
            // C. this letter matched, so set previous_matched to true
            previous_matched = true;
        } else {
            // D. this letter didn't match, so set the previous_matched to false
            previous_matched = false;
        }
    }
    if waiting_for.is_none() {
        Some(total)
    } else {
        None
    } // nothing left to wait for? Some(total). Otherwise None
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

    #[test]
    fn ranks_adjacent_letters_higher() {
        let steam = score("st", "Steam");
        let sublime = score("st", "Sublime Text");
        assert!(steam > sublime);
    }
}
