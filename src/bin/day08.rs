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
    // harness.run(include_str!("../../inputs/day08.txt").to_string());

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

fn part1(input: Input) -> String {
    println!("PG: {:?}", input);
    let len = input.length;
    let mut start = input.start;
    // let mut buf = vec![0 as char; (len + start) as usize];
    let mut buf = HeapCircularBuffer::with_capacity(input.buffer_size());
    for c in input.seed.chars() {
        buf.push_back(c);
    }

    let mut step = 0;
    loop {
        step += 1;
        // That is, if this step would push our starting point into the negatives
        if buf.len() > (len + start) as usize {
            break;
        }
        let ext = buf.iter().take(step as usize).rev().cloned().collect::<Vec<_>>();
        buf.extend(ext);
        buf.pop_front();
        start -= 1;

        // println!("Step {}: {:?}", step, buf.iter().collect::<String>());
    }

    buf.iter().skip(start as usize).take(len as usize).collect()
}

fn part2(input: Input) -> String {
    "".to_string()
}
