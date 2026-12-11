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
    #[error("line {row_num}: Did not recognise the preciate")]
    UnknownPredicate { row_num: usize, text: String },
    #[error("line {row_num}: Did not recognise name: `{name}`")]
    UnknownName { row_num: usize, name: String },
    #[error("Unknown operator: `{operator}`")]
    UnknownOperator { row_num: usize, operator: String },
}

enum Predicate {
    LessThan {
        left: Option<i64>,
        right: Option<i64>,
    },
    EqualTo {
        left: Option<i64>,
        right: Option<i64>,
    },
    GreaterThan {
        left: Option<i64>,
        right: Option<i64>,
    },
}

impl Predicate {
    fn find_predicate(row_num: usize, calc: &[String]) -> Result<Predicate, DataError> {
        for chunk in calc.windows(3) {
            match chunk[1].as_str() {
                "<" => {
                    let _left = match chunk[0].as_str() {
                        "acc" => None,
                        _ => Some(chunk[0].parse::<i64>().map_err(|source| DataError::Parse {
                            row_num: row_num,
                            text: chunk[0].to_string(),
                            source,
                        })?),
                    };
                    let _right = match chunk[2].as_str() {
                        "acc" => None,
                        _ => Some(chunk[0].parse::<i64>().map_err(|source| DataError::Parse {
                            row_num: row_num,
                            text: chunk[0].to_string(),
                            source,
                        })?),
                    };
                    return Ok(Predicate::LessThan {
                        left: _left,
                        right: _right,
                    });
                }
                "==" => {
                    let _left = match chunk[0].as_str() {
                        "acc" => None,
                        _ => Some(chunk[0].parse::<i64>().map_err(|source| DataError::Parse {
                            row_num: row_num,
                            text: chunk[0].to_string(),
                            source,
                        })?),
                    };
                    let _right = match chunk[2].as_str() {
                        "acc" => None,
                        _ => Some(chunk[0].parse::<i64>().map_err(|source| DataError::Parse {
                            row_num: row_num,
                            text: chunk[0].to_string(),
                            source,
                        })?),
                    };
                    return Ok(Predicate::EqualTo {
                        left: _left,
                        right: _right,
                    });
                }
                ">" => {
                    let _left = match chunk[0].as_str() {
                        "acc" => None,
                        _ => Some(chunk[0].parse::<i64>().map_err(|source| DataError::Parse {
                            row_num: row_num,
                            text: chunk[0].to_string(),
                            source,
                        })?),
                    };
                    let _right = match chunk[2].as_str() {
                        "acc" => None,
                        _ => Some(chunk[0].parse::<i64>().map_err(|source| DataError::Parse {
                            row_num: row_num,
                            text: chunk[0].to_string(),
                            source,
                        })?),
                    };
                    return Ok(Predicate::GreaterThan {
                        left: _left,
                        right: _right,
                    });
                }
                _ => (),
            }
        }
        Err(DataError::UnknownPredicate {
            row_num: row_num,
            text: calc.join(" "),
        })?
    }
}

enum Operation {
    Add {
        left: Option<i64>,
        right: Option<i64>,
    },
    Subtract {
        left: Option<i64>,
        right: Option<i64>,
    },
}

fn parse_operand(row_num: usize, text: &str) -> Result<Option<i64>, DataError> {
    if text == "acc" {
        return Ok(None);
    }
    text.parse::<i64>()
        .map(Some)
        .map_err(|source| DataError::Parse {
            row_num,
            text: text.to_string(),
            source,
        })
}

impl Operation {
    fn from_strings(row_num: usize, strings: &[String]) -> Result<Operation, DataError> {
        assert!(strings.len() == 3);

        let left = parse_operand(row_num, &strings[0])?;
        let right = parse_operand(row_num, &strings[2])?;

        let operation = match strings[1].as_str() {
            "+" => Ok(Operation::Add {
                left: left,
                right: right,
            }),
            "-" => Ok(Operation::Subtract {
                left: left,
                right: right,
            }),
            _ => {
                return Err(DataError::UnknownOperator {
                    row_num: row_num,
                    operator: strings[1].to_string(),
                });
            }
        };
        operation
    }
}

struct Calculation {
    assignee: Option<i64>,
    operation: Option<Operation>,
    predicate: Option<Predicate>,
}

impl Default for Calculation {
    fn default() -> Self {
        Calculation {
            assignee: None,
            operation: None,
            predicate: None,
        }
    }
}

impl Calculation {
    fn set_assignee(&mut self, val: i64) -> () {
        self.assignee = Some(val);
    }
}

fn load_instructions(path: &str) -> Result<Vec<Vec<String>>, DataError> {
    let contents = std::fs::read_to_string(path).map_err(|source| DataError::Open {
        path: path.to_string(),
        source,
    })?;

    Ok(contents
        .lines()
        .map(|s| s.split(' ').map(|c| c.to_string()).collect())
        .collect())
}

fn parse_calculations(calcs: &[Vec<String>], initial_val: i64) -> Result<(), DataError> {
    for (i, calc) in calcs.iter().enumerate() {
        let mut calculation = Calculation::default();
        let mut assignee_found = false;
        let mut calc_found = false;
        for (j, txt) in calc.iter().enumerate() {
            if txt == "=" && !assignee_found {
                if calc[j - 1] != "acc" {
                    return Err(DataError::UnknownName {
                        row_num: i,
                        name: calc[j - 1].to_string(),
                    });
                } else {
                    if i == 0 {
                        calculation.set_assignee(initial_val);
                    }
                }
            } else if assignee_found && txt != "=" && !calc_found {
                let op = Operation::from_strings(i, &calc[j..j + 2])?;
                calculation.operation = Some(op);
            }
        }
        if calc.contains(&"if".to_string()) {
            let predicate = Predicate::find_predicate(i, calc).ok();
            calculation.predicate = predicate;
        }
    }
    Ok(())
}

fn main() {
    let data = load_instructions("test.txt");
}
