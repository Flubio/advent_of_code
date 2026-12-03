/// Runs the body once, then repeats while the condition is true.
///
/// ```
/// use aoc_lib::do_loop;
///
/// let mut count = 0;
/// do_loop!({
///     count += 1;
/// } while count < 3);
/// assert_eq!(count, 3);
///
/// do_loop!({
///     count += 1;
/// } while false);
/// assert_eq!(count, 4);
/// ```
#[macro_export]
macro_rules! do_loop {(
    $body:block while $cond:expr
) => ({
    let mut first = true;
    while ::core::mem::replace(&mut first, false) || $cond
        $body
})}
