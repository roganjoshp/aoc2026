use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;
use std::io;
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Error, Debug)]
enum DataError {
    #[error("could not open `{path}`")]
    Open {
        path: String,
        #[source]
        source: io::Error,
    },
    #[error("line {row_num}: could not parse `{text}` as i32")]
    Parse {
        row_num: usize,
        text: String,
        #[source]
        source: ParseIntError,
    },
}

fn load_data(path: &str) -> Result<Vec<i32>, DataError> {
    let contents = std::fs::read_to_string(path).map_err(|source| DataError::Open {
        path: path.to_string(),
        source,
    })?;

    contents
        .lines()
        .enumerate()
        .map(|(i, val)| (i + 1, val.trim()))
        .filter(|(_, text)| !text.is_empty())
        .map(|(row_num, txt)| {
            txt.parse::<i32>().map_err(|source| DataError::Parse {
                row_num,
                text: txt.to_string(),
                source,
            })
        })
        .collect()
}

fn get_frequency_list(data: &[i32], num_vals: usize, reverse: bool) -> Vec<i32> {
    let counter = data
        .iter()
        .fold(HashMap::<i32, i32>::new(), |mut acc, &num| {
            *acc.entry(num).or_default() += 1;
            acc
        });
    let mut counts = counter.into_iter().collect::<Vec<(i32, i32)>>();

    if reverse == true {
        counts.sort_unstable_by_key(|&(num, count)| (Reverse(count), num));
    } else {
        counts.sort_unstable_by_key(|&(num, count)| (count, num));
    }
    counts.truncate(num_vals);
    counts.iter().map(|(key, _)| *key).collect::<Vec<i32>>()
}

fn get_product(data: &[i32]) -> i64 {
    data.iter().map(|val| *val as i64).product()
}

fn main() {
    match load_data("data.txt") {
        Ok(data) => {
            let most_freq = get_frequency_list(&data, 3, false);
            dbg!(&get_product(&most_freq));
        }
        Err(e) => {
            eprintln!("error: {e}");
            let mut cause = e.source();
            while let Some(c) = cause {
                eprintln!("  caused by: {c}");
                cause = c.source();
            }
            std::process::exit(1);
        }
    }
}
