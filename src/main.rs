use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::{io, thread};

const MEALS: u32 = 3;

// A fork is simply a shared mutex.
// Using an alias makes the intent clearer.
type Fork = Arc<Mutex<()>>;

struct Philosopher {
    id: usize,
    left_fork: Fork,
    right_fork: Fork,
}

impl Philosopher {
    fn new(id: usize, left_fork: Fork, right_fork: Fork) -> Self {
        Philosopher {
            id,
            left_fork,
            right_fork,
        }
    }

    fn dine(&self, philosophers_count: usize) {
        for meal in 0..MEALS {
            println!("Философ {} думает", self.id);
            thread::sleep(Duration::from_millis(500));

            if self.id < (self.id + 1) % philosophers_count {
                let left = self.left_fork.lock().unwrap();
                println!("Философ {} взял левую вилку", self.id);
                let right = self.right_fork.lock().unwrap();
                println!("Философ {} взял правую вилку", self.id);

                println!("Философ {} обедает (блюдо №{}).", self.id, meal + 1);
                thread::sleep(Duration::from_millis(300));

                drop(right);
                println!("Философ {} положил правую вилку", self.id);
                drop(left);
                println!("Философ {} положил левую вилку", self.id);
            } else {
                let right = self.right_fork.lock().unwrap();
                println!("Философ {} взял правую вилку", self.id);
                let left = self.left_fork.lock().unwrap();
                println!("Философ {} взял левую вилку", self.id);

                println!("Философ {} обедает (блюдо №{}).", self.id, meal + 1);
                thread::sleep(Duration::from_millis(300));

                drop(left);
                println!("Философ {} положил левую вилку", self.id);
                drop(right);
                println!("Философ {} положил правую вилку", self.id);
            };
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Не удалось считать N");
    let philosophers_count: usize = input.trim().parse().expect("Вы ввели не число");
    assert!(philosophers_count >= 5, "Введенное N < 5");

    let forks: Vec<Fork> = (0..philosophers_count)
        .map(|_| Arc::new(Mutex::new(())))
        .collect();

    let mut handles = vec![];

    for i in 0..philosophers_count {
        let left = Arc::clone(&forks[i]);
        let right = Arc::clone(&forks[(i + 1) % philosophers_count]);

        let philosopher = Philosopher::new(i + 1, left, right);
        let handle = thread::spawn(move || {
            philosopher.dine(philosophers_count);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Все философы съели {} блюд", MEALS);
}
