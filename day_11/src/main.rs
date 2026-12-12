use std::collections::btree_map::Range;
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
    #[error("line {row_num}: Did not recognise the predicate")]
    UnknownPredicate { row_num: usize, text: String },
    #[error("line {row_num}: Did not recognise name: `{name}`")]
    UnknownName { row_num: usize, name: String },
    #[error("Unknown operator: `{operator}`")]
    UnknownOperator { row_num: usize, operator: String },
    #[error("Two unknowns on row: `{row_num}`")]
    TwoUnknowns { row_num: usize },
    #[error("Error in calculation on row: `{row_num}`")]
    CalculationError { row_num: usize },
    #[error("Unknown operation encountered")]
    UnknownOperation,
}

#[derive(Error, Debug)]
enum CalculationError {}

fn parse_to_int(row_num: usize, val: &str) -> Result<i64, DataError> {
    Ok(val.parse::<i64>().map_err(|source| DataError::Parse {
        row_num: row_num,
        text: val.to_string(),
        source,
    })?)
}

#[derive(Debug, Copy, Clone)]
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

#[derive(Debug, Copy, Clone)]
enum Predicate {
    LessThan { vals: LeftRight },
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

#[derive(Debug, Copy, Clone)]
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

#[derive(Debug, Copy, Clone)]
struct Calculation {
    operation: Option<Operation>,
    predicate: Option<Predicate>,
    predicate_passed: bool,
}

impl Default for Calculation {
    fn default() -> Self {
        Calculation {
            operation: None,
            predicate: None,
            predicate_passed: false,
        }
    }
}

impl Calculation {
    fn passes_predicate(&mut self, start_val: i64) -> bool {
        match &self.predicate {
            Some(Predicate::GreaterThan { vals }) => {
                let left = vals.left.unwrap_or(start_val);
                let right = vals.right.unwrap_or(start_val);
                self.predicate_passed = left > right;
                return left > right;
            }
            Some(Predicate::LessThan { vals }) => {
                let left = vals.left.unwrap_or(start_val);
                let right = vals.right.unwrap_or(start_val);
                self.predicate_passed = left < right;
                return left < right;
            }
            None => true,
        }
    }

    fn run(&mut self, start_val: i64, row_num: usize) -> Result<i64, DataError> {
        if !self.passes_predicate(start_val) {
            return Ok(start_val);
        }
        match &self.operation {
            Some(Operation::Add { vals }) => {
                return Ok(vals.left.unwrap_or(start_val) + vals.right.unwrap_or(start_val));
            }
            Some(Operation::Subtract { vals }) => {
                return Ok(vals.left.unwrap_or(start_val) - vals.right.unwrap_or(start_val));
            }
            None => Err(DataError::CalculationError { row_num }),
        }
    }
}

#[derive(Debug, Clone)]
struct CalcStage {
    targets: Vec<i64>,
    calc: Calculation,
    valid_inputs: Vec<i64>,
}

impl CalcStage {
    fn new(calc: &Calculation) -> Self {
        CalcStage {
            targets: Vec::new(),
            calc: calc.clone(),
            valid_inputs: Vec::new(),
        }
    }

    fn set_target(&mut self, target: i64) -> () {
        self.targets.push(target);
        dbg!("Set target}", &self.targets);
    }

    fn acquire_targets(&mut self, next_stage: &CalcStage) -> () {
        self.targets = next_stage.valid_inputs.clone();
    }

    fn get_potential_inputs(&mut self) -> Result<Vec<i64>, DataError> {
        match self.calc.operation {
            Some(Operation::Add { vals }) => {
                dbg!(&self.targets);
                return Ok(self
                    .targets
                    .iter()
                    .map(|&t| t - vals.left.unwrap_or(0) - vals.right.unwrap_or(0))
                    .collect());
            }
            Some(Operation::Subtract { vals }) => {
                return Ok(self
                    .targets
                    .iter()
                    .map(|&t| t + vals.left.unwrap_or(0) + vals.right.unwrap_or(0))
                    .collect());
            }
            None => {
                return Err(DataError::UnknownOperation);
            }
        }
    }

    fn process_all(&mut self) -> Result<(), DataError> {
        let potential_inputs = self.get_potential_inputs()?;
        dbg!(&potential_inputs);
        match self.calc.predicate {
            Some(Predicate::GreaterThan { vals }) => {
                for input in potential_inputs {
                    if input <= vals.right.unwrap() {
                        self.valid_inputs.push(input);
                    }
                }
                for target in &self.targets {
                    if *target > vals.right.unwrap() {
                        self.valid_inputs.push(*target);
                    }
                }
            }
            Some(Predicate::LessThan { vals }) => {
                for input in potential_inputs {
                    if input >= vals.right.unwrap() {
                        self.valid_inputs.push(input);
                    }
                }
                for target in &self.targets {
                    if *target < vals.right.unwrap() {
                        self.valid_inputs.push(*target);
                    }
                }
            }
            None => {
                for target in potential_inputs {
                    self.valid_inputs.push(target);
                }
            }
        }
        Ok(())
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

fn run_calcs(start_val: i64, calcs: &mut [Calculation]) -> Result<i64, DataError> {
    let mut running_val = start_val;
    for (i, calc) in calcs.iter_mut().enumerate() {
        running_val = calc.run(running_val, i)?;
    }
    return Ok(running_val);
}

fn backtrack_calcs(end_val: i64, calcs: &[Calculation]) -> Result<(), DataError> {
    let mut backtracks: Vec<CalcStage> = Vec::new();
    for (i, calc) in calcs.iter().rev().enumerate() {
        let mut stage = CalcStage::new(calc);
        if i == 0 {
            stage.set_target(end_val);
        }
        backtracks.push(stage.clone());
    }
    backtracks[0].process_all()?;
    for i in 1..backtracks.len() {
        let prev_stage = backtracks[i - 1].clone();
        backtracks[i].acquire_targets(&prev_stage);
        backtracks[i].process_all()?;
    }
    for b in backtracks {
        dbg!(b);
        println!("*****");
    }

    Ok(())
}

fn main() {
    let data = load_instructions("test.txt").unwrap();
    // dbg!(&data);
    let mut calcs = parse_calculations(&data).unwrap();
    // dbg!(&calcs);

    // Part 1
    dbg!(run_calcs(2026, &mut calcs));

    // Part 2
    let tests = vec![
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];

    backtrack_calcs(2026, &calcs);

    // run_calcs(2026, &mut calcs);
    // for t in tests {
    //     get_relevant_predicates(t, &mut calcs);
    // }
}
