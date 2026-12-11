use circular_buffer::HeapCircularBuffer;
use aoc2026::Harness;

fn main() -> anyhow::Result<()> {
    let harness = Harness::new(
        8,
        parser,
        part1,
        part2,
    );

    harness.test()?;
    harness.run(include_str!("../../inputs/day08.txt").to_string());

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct PasswordGenerator {
    seed: String,
    start: u64,
    length: u64,
}

impl PasswordGenerator {
    fn buffer_size(&self) -> usize {
        (self.length + self.start + 1) as usize
    }

    fn estimated_steps(&self) -> usize {
        let n = self.buffer_size() as f64;
        ((((8.0 * n + 1.0).sqrt() - 1.0) / 2.0).ceil() - 1.0) as usize
    }
}

type Input = PasswordGenerator;

fn parser(input: String) -> Input {
    let mut lines = input.lines();
    let (seed, start, length) = (lines.next().unwrap(), lines.next().unwrap(), lines.next().unwrap());
    PasswordGenerator {
        seed: seed.split(": ").skip(1).next().unwrap().to_string(),
        start: start.split(": ").skip(1).next().unwrap().parse::<u64>().unwrap() - 1,
        length: length.split(": ").skip(1).next().unwrap().parse().unwrap(),
    }
}

fn solve(input: Input) -> String {
    /*
    appended_index = index - len(seed)
    window_start = integer_triangular_root(appended_index)
    block_start = triangular_number(window_start)
    block_index = appended_index - block_start

    window_end = window_start + window_start
    return letter_at(window_end - block_index, seed)
     */

    fn letter_at(seed: &str, i: usize) -> char {
        if i < seed.len() {
            return seed.chars().nth(i).unwrap();
        }

        let appended_index = i - seed.len() as usize;
        let window_start = (((8 * appended_index + 1) as f64).sqrt() - 1.0) / 2.0;
        let window_start = window_start.floor() as u64;
        let block_start = window_start * (window_start + 1) / 2;
        let block_index = appended_index as u64 - block_start as u64;

        let window_end = window_start + window_start;
        letter_at(seed, (window_end - block_index) as usize)
    }

    return (0..input.length).map(|i| i + input.start).map(|i| letter_at(&input.seed, i as usize)).collect::<String>();
}

fn part1(input: Input) -> String {
    solve(input)
}

fn part2(input: Input) -> String {
    let input = PasswordGenerator {
        seed: input.seed,
        start: 100000000000000 + input.start,
        length: input.length,
    };
    
    solve(input)
}

/*
abcde a cb edc caed ebcae cdebca accdebc deaccdeb bedeaccde acbedeaccd ceacbedeacc
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc

          ceacbedeacc             (step 11) [REMOVE d] + add indices 2,4
            acbedeaccd            (step 10) [REMOVE e] + add indices 0,2
              bedeaccde           (step 9)  [REMOVE b] + add indices 1,4
                deaccdeb          (step 8)  [REMOVE c] + add indices 3,4
                  accdebc         (step 7)  [REMOVE a] + add indices 0,2
                    cdebca        (step 6)  [REMOVE e] + add indices 2,3
                      ebcae       (step 5)  [REMOVE d] + add indices 4,1
                        caed      (step 4)  [REMOVE c] + add indices 2,0
                          edc     (step 3)  [REMOVE b] + add indices 4,3
                            cb    (step 2)  [REMOVE a] + add indices 2,1
                              a   (step 1)  "a"


 */
