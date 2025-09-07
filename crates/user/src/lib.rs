use interface::TruthFinder;

pub fn print_answer<T: TruthFinder>() {
    println!("{}", T::answer_to_everything());
}
