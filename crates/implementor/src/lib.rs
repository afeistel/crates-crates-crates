use interface::TruthFinder;

pub struct FourtyTwo;

impl TruthFinder for FourtyTwo {
    fn answer_to_everything() -> u8 {
        42
    }
}
