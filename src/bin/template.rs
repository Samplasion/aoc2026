use aoc2026::Harness;

fn main() -> anyhow::Result<()> {
    let harness = Harness::new(
        0,
        parser,
        part1,
        part2,
    );

    harness.test()?;
    // harness.run(include_str!("../../inputs/day00.txt").to_string());

    Ok(())
}

type Input = String;

fn parser(input: String) -> Input {
    input
}

fn part1(input: Input) -> String {
    todo!();
}

fn part2(input: Input) -> String {
    todo!();
}