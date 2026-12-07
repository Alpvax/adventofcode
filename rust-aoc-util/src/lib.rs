// #[macro_export]
// macro_rules! aoc_input {
//     // () => {

//     // };
//     // (day $day:literal) => {
//     //     const INPUT: &str = include_str!(const_str::format!(""))
//     // };
//     // ($($name:ident = $)) => {};
//     // (@input $filename:literal) => {
//     //     include_str!(concat!("../../input/", $filename, ".txt"))
//     // };
// };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
