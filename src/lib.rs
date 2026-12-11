use std::any::Any;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use anyhow::bail;

pub mod utils;

pub struct Harness<Parser, State, P1, Res1, P2, Res2>
    where Parser: Fn(String) -> State,
      P1: Fn(State) -> Res1,
      P2: Fn(State) -> Res2,
      State: Clone,
      Res1: std::fmt::Display,
      Res2: std::fmt::Display,
{
    day: u8,
    parser: Parser,
    part1: P1,
    part2: P2,
}

impl<'a, Parser, State, P1, Res1, P2, Res2> Harness<Parser, State, P1, Res1, P2, Res2>
    where Parser: Fn(String) -> State + std::panic::RefUnwindSafe,
      P1: Fn(State) -> Res1 + std::panic::RefUnwindSafe,
      P2: Fn(State) -> Res2 + std::panic::RefUnwindSafe,
      State: Clone + std::panic::UnwindSafe + std::panic::RefUnwindSafe,
      Res1: std::fmt::Display + FromStr + PartialEq,
      Res2: std::fmt::Display + FromStr + PartialEq,
{
    pub fn new(day: u8, parser: Parser, part1: P1, part2: P2) -> Self {
        Self { day, parser, part1, part2 }
    }

    pub fn run(&self, input: String) -> (Res1, Res2) {
        println!("--- Running Advent of Code day {} ---", self.day);

        let (res1, res2) = self._run_inner(input).unwrap();

        (res1, res2)
    }

    fn _run_inner(&self, input: String) -> anyhow::Result<(Res1, Res2)> {
        let state = (self.parser)(input);

        let now = std::time::SystemTime::now();
        let res1 = std::panic::catch_unwind(|| (self.part1)(state.clone())).map_err(|_| anyhow::anyhow!("Part 1 panicked while executing!"))?;
        let t1 = now.elapsed()?;

        println!("Part 1 [{}]: {}", print_duration(&t1), res1);

        let res2 = std::panic::catch_unwind(|| (self.part2)(state)).map_err(|_| anyhow::anyhow!("Part 2 panicked while executing!"))?;
        let t2 = now.elapsed()? - t1;
        println!("Part 2 [{}]: {}", print_duration(&t2), res2);

        Ok((res1, res2))
    }

    pub fn test(&self) -> anyhow::Result<()>
        where
            <Res1 as FromStr>::Err: Send + Sync + std::error::Error + 'static,
            <Res2 as FromStr>::Err: Send + Sync + std::error::Error + 'static {
        let inputs = get_test_inputs(self.day);

        println!("--- Testing Advent of Code day {} ---", self.day);

        let mut tests = 0;
        for input in inputs {
            tests += 1;
            println!("Running test {tests}");

            let input = std::fs::read_to_string(input)?;

            let expected = input.lines().take(2).collect::<Vec<&str>>();
            let exp1 = FromStr::from_str(expected[0])?;
            let exp2 = FromStr::from_str(expected[1])?;
            let input = input.lines().skip(2).collect::<Vec<&str>>().join("\n");

            let (r1, r2) = self._run_inner(input)?;

            if r1 != exp1 {
                bail!("Test {} (part 1) failed: expected {}, got {}", tests, exp1, r1);
            } else {
                println!("Test {} (part 1) passed!", tests);
            }

            if r2 != exp2 {
                bail!("Test {} (part 2) failed: expected {}, got {}", tests, exp2, r2);
            } else {
                println!("Test {} (part 2) passed!", tests);
            }
            println!();
        }

        println!("All {} tests passed!", tests);
        println!();

        Ok(())
    }
}

fn print_duration(dur: &std::time::Duration) -> String {
    let ms = dur.as_millis();
    let ns = dur.subsec_nanos();
    format!("{}.{:03} ms", ms, ns)
}

fn get_test_inputs(day: u8) -> Vec<PathBuf> {
    let current_dir = std::env::current_dir().unwrap();
    let directory = current_dir.join("tests").join(format!("day{:02}", day));
    println!("Reading inputs from {}", directory.display());
    return std::fs::read_dir(directory).unwrap().map(|entry| entry.unwrap().path()).collect();
}