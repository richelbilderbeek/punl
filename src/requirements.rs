//! The requirements of the game, in `docs/requirements.md`.
//!
//! Each requirement has a number, such as R1.2.
//! Each requirement that is done is tested by one minimal test,
//! of which the documentation says which requirement it tests, such as `/// Tests R1.2: ...`.

/// The numbers of the requirements, and if these are done
pub fn requirements(text: &str) -> Vec<(String, bool)> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim_start();
            let done = line.starts_with("- [x] R");
            if !done && !line.starts_with("- [ ] R") {
                return None;
            }
            let number = line[6..].split(':').next()?;
            Some((number.to_string(), done))
        })
        .collect()
}

/// The numbers of the requirements that a source file tests, one for every test
pub fn tested(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let rest = line.trim_start().strip_prefix("/// Tests R")?;
            Some(format!("R{}", rest.split(':').next()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All Rust files of the game, with their text
    fn sources() -> Vec<(String, String)> {
        let mut files = Vec::new();
        for folder in ["src", "examples", "tests"] {
            let Ok(entries) = std::fs::read_dir(folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|extension| extension == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    files.push((path.display().to_string(), text));
                }
            }
        }
        files
    }

    #[test]
    fn requirements_are_read_with_their_numbers() {
        assert_eq!(
            requirements("# Title\n- [x] R1.1: Done\n    - [ ] R1.1.1: Not done\ntext"),
            vec![("R1.1".to_string(), true), ("R1.1.1".to_string(), false)]
        );
        assert_eq!(
            tested("    /// Tests R2.3: Something\n    /// Other\n"),
            vec!["R2.3".to_string()]
        );
    }

    /// Tests R1.14: Each requirement has a number, and each requirement that is done
    /// is tested by one minimal test
    #[test]
    fn every_requirement_that_is_done_is_tested_by_one_test() {
        let text = std::fs::read_to_string("docs/requirements.md").unwrap();
        let requirements = requirements(&text);
        let mut numbers: Vec<&String> = requirements.iter().map(|(number, _)| number).collect();
        numbers.dedup();
        assert_eq!(numbers.len(), requirements.len(), "Every number is unique");
        let tested: Vec<String> = sources()
            .iter()
            .flat_map(|(_, source)| tested(source))
            .collect();
        let mut problems = Vec::new();
        for (number, done) in &requirements {
            let count = tested.iter().filter(|tested| *tested == number).count();
            if *done && count != 1 {
                problems.push(format!("{number} is tested {count} times"));
            }
        }
        for number in &tested {
            if !requirements
                .iter()
                .any(|(requirement, _)| requirement == number)
            {
                problems.push(format!("{number} is tested, but is not a requirement"));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
