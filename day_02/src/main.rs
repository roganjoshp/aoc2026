use std::fs;
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
enum DataError {
    #[error("could not open `{path}`")]
    Open {
        path: String,
        #[source]
        source: io::Error,
    },
}

#[derive(Debug, Clone)]
struct Directions {
    map: Vec<char>,
    pos: usize,
}

impl Directions {
    fn new(map: &str) -> Self {
        Self {
            map: map.trim().chars().collect(),
            pos: 0,
        }
    }
}

fn read_instructions(filename: &str) -> Result<(), DataError> {
    let input = fs::read_to_string(filename).map_err(|source| DataError::Open {
        path: filename.to_owned(),
        source,
    })?;

    Ok(())
}

fn main() {
    let test = vec![1, 2, 3, 4];
    let mut cycler = test.iter().cycle();

    dbg!(&cycler.position(|&r| r == 3));
    dbg!(&cycler.position(|&r| r == 3));
}
