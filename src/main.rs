use std::io::Write;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::{io, thread};

const MEALS: u32 = 1000;

enum Operation {
    Take,
    Place,
    Think,
    Dine,
    EndThink,
    EndDine,
}

enum Side {
    Left,
    Right,
    None,
}

type Message = (usize, Operation, Side);

struct PhilosopherDisplay {
    id: usize,
    is_dining: bool,
    is_thinking: bool,
    left_fork: bool,
    right_fork: bool,
}

struct StateDisplay {
    philosophers: Vec<PhilosopherDisplay>,
}

struct Observer {
    rx: Receiver<Message>,
    philosophers_count: usize,
}

impl Observer {
    pub fn run(self) {
        let mut state = StateDisplay {
            philosophers: (0..self.philosophers_count)
                .map(|i| PhilosopherDisplay {
                    id: i + 1,
                    is_dining: false,
                    is_thinking: false,
                    left_fork: false,
                    right_fork: false,
                })
                .collect(),
        };
        println!();

        for (id, op, side) in self.rx.iter() {
            Self::update(&mut state, id - 1, op, side);
            Self::print(&state);
        }
    }

    fn update(state: &mut StateDisplay, philosopher_id: usize, op: Operation, side: Side) {
        match (op, side) {
            (Operation::Dine, Side::None) => {
                state.philosophers[philosopher_id].is_dining = true;
            }
            (Operation::Think, Side::None) => {
                state.philosophers[philosopher_id].is_thinking = true;
            }
            (Operation::EndDine, Side::None) => {
                state.philosophers[philosopher_id].is_dining = false;
            }
            (Operation::EndThink, Side::None) => {
                state.philosophers[philosopher_id].is_thinking = false;
            }
            (Operation::Take, Side::Left) => {
                state.philosophers[philosopher_id].left_fork = true;
            }
            (Operation::Take, Side::Right) => {
                state.philosophers[philosopher_id].right_fork = true;
            }
            (Operation::Place, Side::Left) => {
                state.philosophers[philosopher_id].left_fork = false;
            }
            (Operation::Place, Side::Right) => {
                state.philosophers[philosopher_id].right_fork = false;
            }
            _ => panic!("invalid state!"),
        }
    }

    fn print(state: &StateDisplay) {
        let mut next_fork = state
            .philosophers
            .last()
            .map(|x| x.right_fork)
            .unwrap_or(false);
        print!("\r");
        for _ in state.philosophers.iter() {
            print!("   ");
        }
        print!("\r");
        io::stdout().flush();
        for p in state.philosophers.iter() {
            if p.left_fork {
                print!(" |");
            } else if !next_fork {
                print!("| ");
            } else {
                if p.id == 1 {
                    print!("  ");
                } else {
                    print!(" ");
                }
                next_fork = false;
            }

            if p.is_dining {
                print!("U");
            } else if p.is_thinking {
                print!("@");
            } else {
                print!("O");
            }

            if p.right_fork {
                print!("| ");
                next_fork = true;
            } else {
                print!(" ");
            }
        }
        print!("   ");
        io::stdout().flush();
    }
}

type Fork = Arc<Mutex<()>>;

struct Philosopher {
    id: usize,
    left_fork: Fork,
    right_fork: Fork,

    tx: Sender<Message>,
}

impl Philosopher {
    fn new(id: usize, left_fork: Fork, right_fork: Fork, tx: Sender<Message>) -> Self {
        Philosopher {
            id,
            left_fork,
            right_fork,
            tx,
        }
    }

    fn dine(&self, philosophers_count: usize) {
        for meal in 0..MEALS {
            self.tx
                .send((self.id, Operation::Think, Side::None))
                .unwrap();
            thread::sleep(Duration::from_millis(500));
            self.tx
                .send((self.id, Operation::EndThink, Side::None))
                .unwrap();

            if self.id < (self.id + 1) % philosophers_count {
                let left = self.left_fork.lock().unwrap();
                self.tx
                    .send((self.id, Operation::Take, Side::Left))
                    .unwrap();
                let right = self.right_fork.lock().unwrap();
                self.tx
                    .send((self.id, Operation::Take, Side::Right))
                    .unwrap();

                self.tx
                    .send((self.id, Operation::Dine, Side::None))
                    .unwrap();
                thread::sleep(Duration::from_millis(300));
                self.tx
                    .send((self.id, Operation::EndDine, Side::None))
                    .unwrap();

                drop(right);
                self.tx
                    .send((self.id, Operation::Place, Side::Right))
                    .unwrap();
                drop(left);
                self.tx
                    .send((self.id, Operation::Place, Side::Left))
                    .unwrap();
            } else {
                let right = self.right_fork.lock().unwrap();
                self.tx
                    .send((self.id, Operation::Take, Side::Right))
                    .unwrap();
                let left = self.left_fork.lock().unwrap();
                self.tx
                    .send((self.id, Operation::Take, Side::Left))
                    .unwrap();

                self.tx
                    .send((self.id, Operation::Dine, Side::None))
                    .unwrap();
                thread::sleep(Duration::from_millis(300));
                self.tx
                    .send((self.id, Operation::EndDine, Side::None))
                    .unwrap();

                drop(left);
                self.tx
                    .send((self.id, Operation::Place, Side::Left))
                    .unwrap();
                drop(right);
                self.tx
                    .send((self.id, Operation::Place, Side::Right))
                    .unwrap();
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

    let (tx, rx) = mpsc::channel();

    let observer = Observer {
        rx,
        philosophers_count,
    };
    let observer_handle = thread::spawn(|| observer.run());

    for i in 0..philosophers_count {
        let left = Arc::clone(&forks[i]);
        let right = Arc::clone(&forks[(i + 1) % philosophers_count]);

        let philosopher = Philosopher::new(i + 1, left, right, tx.clone());
        let handle = thread::spawn(move || {
            philosopher.dine(philosophers_count);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    observer_handle.join().unwrap();

    println!("Все философы съели {} блюд", MEALS);
}
