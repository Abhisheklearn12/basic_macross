// Basic Declarative Macro

// Simple macro with no arguments
macro_rules! say_hello {
    () => {
        println!("Hello from a macro!");
    };
}

// Macro with expression argument
macro_rules! create_function {
    ($func_name:ident) => {
        fn $func_name() {
            println!("Function {:?} was called", stringify!($func_name));
        }
    };
}

// Macro with multiple patterns
macro_rules! test {
    ($left:expr; and $right:expr) => {
        println!(
            "{:?} and {:?} is {:?}",
            stringify!($left),
            stringify!($right),
            $left && $right
        )
    };
    ($left:expr; or $right:expr) => {
        println!(
            "{:?} or {:?} is {:?}",
            stringify!($left),
            stringify!($right),
            $left || $right
        )
    };
}

fn main() {
    say_hello!();

    create_function!(foo);
    foo();

    test!(1 + 1 == 2; and 2 + 2 == 4);
    test!(true; or false);
}
