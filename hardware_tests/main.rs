mod camera_test;

use std::collections::BTreeMap;
use std::io::stdin;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use tokio;

use crate::camera_test::cam_test;


fn main() {
    let mut tests: BTreeMap<String, Box<fn() -> ()>> = BTreeMap::new();
    tests.insert("Camera".to_string(), Box::new(cam_test));

    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_flag_clone = stop_flag.clone();
    ctrlc::set_handler(move || {
        stop_flag_clone.store(true, std::sync::atomic::Ordering::SeqCst);
    });

    while stop_flag.load(std::sync::atomic::Ordering::SeqCst) {
        println!("Choose the test to run:");
        for (index, key) in tests.keys().enumerate() {
            println!("\t{}: {}", index, key);
        }

        println!("\nEnter selection here: ");
        let mut selection = String::new();
        stdin().read_line(&mut selection).expect("failed to read line");
        let selection = selection.trim();

        match selection.parse::<i32>() {
            Ok(selection) => {
                if selection < 0 || selection >= tests.len() as i32 {
                    println!("Invalid selection: {}", selection);
                }
                else {
                    println!("Running {}", selection);
                    let key = tests.keys().nth(selection as usize).cloned().unwrap();
                    let test = tests.get_mut(&key).unwrap();
                    test();
                    println!("Done");
                }
            },
            Err(..) => println!("Invalid selection."),
        }
    }

    println!("Bye!")
}