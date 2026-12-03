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

impl<Parser, State, P1, Res1, P2, Res2> Harness<Parser, State, P1, Res1, P2, Res2>
    where Parser: Fn(String) -> State,
      P1: Fn(State) -> Res1,
      P2: Fn(State) -> Res2,
      State: Clone,
      Res1: std::fmt::Display,
      Res2: std::fmt::Display,
{
    pub fn new(day: u8, parser: Parser, part1: P1, part2: P2) -> Self {
        Self { day, parser, part1, part2 }
    }

    pub fn run(&self, input: String) -> (Res1, Res2) {
        let state = (self.parser)(input);

        println!("--- Advent of Code day {} ---", self.day);

        let now = std::time::SystemTime::now();
        let res1 = (self.part1)(state.clone());
        let t1 = now.elapsed().unwrap();
        let res2 = (self.part2)(state);
        let t2 = now.elapsed().unwrap() - t1;

        println!("Part 1 [{}]: {}", print_duration(&t1), res1);
        println!("Part 2 [{}]: {}", print_duration(&t2), res2);

        (res1, res2)
    }
}

fn print_duration(dur: &std::time::Duration) -> String {
    let ms = dur.as_millis();
    let ns = dur.subsec_nanos();
    format!("{}.{:03} ms", ms, ns)
}