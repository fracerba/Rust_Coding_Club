fn fib_tail(n: u32, a: u32, b: u32) -> u32 {
	if n <= 0 {
		a
	} else if n == 1 {
		b
	} else {
		fib_tail (n - 1, a + b, b + (a + b))
	}
}

fn fib(n: u32) -> u32 {
	fib_tail(n, 0, 1)
}

fn collatz_length(n: i32) -> u32 {
	if n == 1 {
		1 as u32
	} else if n % 2 == 0 {
		1 as u32 + collatz_length (n / 2)
	} else {
		1 as u32 + collatz_length (3 * n + 1)
	}
}

fn transpose(matrix: [[i32; 3]; 3]) -> [[i32; 3]; 3] {
	
}

fn main() {
	println!("fib(10) = {}", fib(10));
	println!("fib(20) = {}", fib(20));
	println!("fib(24) = {}\n", fib(24));

	println!("collatz_length(11) = {}", collatz_length(11));
	println!("collatz_length(267) = {}", collatz_length(267));
	println!("collatz_length(2145548456) = {}\n", collatz_length(2145548456));

	let matrix = [
		[1, 2, 3],
		[4, 5, 6],
		[7, 8, 9],
	];

	println!("Originale: {:?}", matrix); // {:#?} esegue un pretty-print per l'array!
}