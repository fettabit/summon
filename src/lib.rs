pub fn score(query: &str, candidate: &str) -> Option<i32> {
    let query = query.to_lowercase();
    let candidate = candidate.to_lowercase();

    let mut letters = query.chars(); // 1. get the letters of the query
    let mut waiting_for = letters.next(); // 2. take the first one: this is what im waiting for

    let mut total = 0;
    // A. make a variable previous_matched that starts with false
    let mut previous_matched = false;
    let mut previous = ' ';
    for c in candidate.chars() {
        // 3. go through each letter of the candidate
        if Some(c) == waiting_for {
            waiting_for = letters.next();
            total += 1;
            if previous == ' ' {
                // checks the character just before the one `c` is on; adds a point if it starts a word.
                total += 1;
            }
            if previous_matched {
                // "side by side"
                // B. if previous_matched is true, add 2 more to total
                total += 2;
            }
            previous_matched = true; // C. this letter matched, so set previous_matched to true
        } else {
            previous_matched = false; // D. this letter didn't match, so set the previous_matched to false
        }
        previous = c;
    }
    if waiting_for.is_none() {
        Some(total) // nothing left to wait for? Some(total). Otherwise None
    } else {
        None
    }
}

pub fn search(query: &str, names: &[&str]) -> Vec<String> {
    // 1. make an empty list called results
    let mut results = Vec::new();
    // 2. go through each name in names
    for name in names {
        // 3. does this name match the query?
        if score(query, name).is_some() {
            results.push(name.to_string());
        }
    }
    // 4. if yes, add it to results
    // 5. hand back results
    results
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

    #[test]
    fn ranks_word_starts_higher() {
        let steam = score("s", "Steam");
        let discord = score("s", "Discord");
        assert!(steam > discord);
    }

    #[test]
    fn search_keeps_only_matches() {
        let names = ["Firefox", "Steam", "Discord"];
        assert_eq!(search("st", &names), ["Steam"]);
    }
}
