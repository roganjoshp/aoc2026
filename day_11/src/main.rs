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
    #[error("Two unknowns on row: `{row_num}`")]
    TwoUnknowns { row_num: usize },
    #[error("Error in calculation")]
    CalculationError { row_num: usize },
}

fn parse_to_int(row_num: usize, val: &str) -> Result<i64, DataError> {
    Ok(val.parse::<i64>().map_err(|source| DataError::Parse {
        row_num: row_num,
        text: val.to_string(),
        source,
    })?)
}

#[derive(Debug)]
struct LeftRight {
    left: Option<i64>,
    right: Option<i64>,
}

impl LeftRight {
    fn from_vals(row_num: usize, left: &str, right: &str) -> Result<Self, DataError> {
        let _left = match left {
            "acc" => None,
            _ => Some(parse_to_int(row_num, left)?),
        };
        let _right = match right {
            "acc" => None,
            _ => Some(parse_to_int(row_num, right)?),
        };
        if _left.is_none() && _right.is_none() {
            return Err(DataError::TwoUnknowns { row_num });
        }
        Ok(LeftRight {
            left: _left,
            right: _right,
        })
    }
}

#[derive(Debug)]
enum Predicate {
    LessThan { vals: LeftRight },
    EqualTo { vals: LeftRight },
    GreaterThan { vals: LeftRight },
}

impl Predicate {
    fn find_predicate(row_num: usize, calc: &[String]) -> Result<Predicate, DataError> {
        for chunk in calc.windows(3) {
            match chunk[1].as_str() {
                "<" => {
                    let leftright = LeftRight::from_vals(row_num, &chunk[0], &chunk[2])?;
                    return Ok(Predicate::LessThan { vals: leftright });
                }
                "==" => {
                    let leftright = LeftRight::from_vals(row_num, &chunk[0], &chunk[2])?;
                    return Ok(Predicate::EqualTo { vals: leftright });
                }
                ">" => {
                    let leftright = LeftRight::from_vals(row_num, &chunk[0], &chunk[2])?;
                    return Ok(Predicate::GreaterThan { vals: leftright });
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

#[derive(Debug)]
enum Operation {
    Add { vals: LeftRight },
    Subtract { vals: LeftRight },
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

        let operation = match strings[1].as_str() {
            "+" => Ok(Operation::Add {
                vals: LeftRight {
                    left: parse_operand(row_num, &strings[0])?,
                    right: parse_operand(row_num, &strings[2])?,
                },
            }),
            "-" => Ok(Operation::Subtract {
                vals: LeftRight {
                    left: parse_operand(row_num, &strings[0])?,
                    right: parse_operand(row_num, &strings[2])?,
                },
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

#[derive(Debug)]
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
    fn passes_predicate(&self, start_val: i64) -> bool {
        match &self.predicate {
            Some(Predicate::GreaterThan { vals }) => {
                let _left = vals.left.unwrap_or(start_val);
                let _right = vals.right.unwrap_or(start_val);
                return _left > _right;
            }
            Some(Predicate::EqualTo { vals }) => {
                let _left = vals.left.unwrap_or(start_val);
                let _right = vals.right.unwrap_or(start_val);
                return _left == _right;
            }
            Some(Predicate::LessThan { vals }) => {
                let _left = vals.left.unwrap_or(start_val);
                let _right = vals.right.unwrap_or(start_val);
                return _left < _right;
            }
            None => false,
        }
    }

    fn run(&self, start_val: i64, row_num: usize) -> Result<i64, DataError> {
        if !self.passes_predicate(start_val) {
            return Ok(start_val);
        }
        match &self.operation {
            Some(Operation::Add { vals }) => {
                let _left = vals.left.unwrap_or(start_val);
                let _right = vals.right.unwrap_or(start_val);
                return Ok(_left + _right);
            }
            Some(Operation::Subtract { vals }) => {
                let _left = vals.left.unwrap_or(start_val);
                let _right = vals.right.unwrap_or(start_val);
                return Ok(_left - _right);
            }
            None => Err(DataError::CalculationError { row_num }),
        }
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

fn parse_calculations(calcs: &[Vec<String>]) -> Result<Vec<Calculation>, DataError> {
    let mut all_calcs: Vec<Calculation> = Vec::new();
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
                }
                assignee_found = true;
            } else if assignee_found && txt != "=" && !calc_found {
                calculation.operation = Some(Operation::from_strings(i, &calc[j..j + 3])?);
                calc_found = true;
            } else if txt == "if" {
                calculation.predicate = Some(Predicate::find_predicate(i, &calc[j + 1..])?);
                break;
            }
        }
        all_calcs.push(calculation);
    }
    Ok(all_calcs)
}

fn run_calcs(start_val: i64, calcs: &[&Calculation]) -> Result<i64, DataError> {
    let mut running_val = start_val;
    for (i, calc) in &calcs.into_iter() {
        running_val = calc.run(start_val, i)?;
    }
    return Ok(running_val);
}

fn main() {
    let data = load_instructions("test.txt").unwrap();
    dbg!(&data);
    let calcs = parse_calculations(&data).unwrap();
    dbg!(&calcs);
    run_calcs(2026, &calcs);
}
