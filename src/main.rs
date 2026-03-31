


fn track_changes() {
    let mut tracker = 0;
    let mut update = || {
        // Your implementation here

        tracker += 1;
        println!("Tracker value: {}", tracker);
        
    };

    update();
    update();
}


fn process_vector<F>(vec: Vec<i32>, f: F) -> Vec<i32>
where
    F: Fn(i32) -> i32,
{
    // Your implementation here

    let mut result = Vec::new();

    for x in vec {
        result.push(f(x));
    }

    result
}


fn main() {

    //q1
    let operation = |a: i32, b: i32| {
        // Your implementation here

        a * b
    };

    println!("Result: {}", operation(10, 5));


    //q2

    track_changes();


    //q3
    let numbers = vec![1, 2, 3];

    let doubled = process_vector(numbers.clone(), |x| {
        // Implement: multiply each number by 2

        x * 2
    });

    let replaced = process_vector(numbers, |x| {
        // Implement: if number > 2, replace with 0, else keep number
        if x > 2 {
            0
        } else {
            x
        }
    });

    println!("Doubled: {:?}", doubled);
    println!("Replaced: {:?}", replaced);


}