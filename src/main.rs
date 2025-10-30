use rand::Rng;
use std::{fmt, io}; // @xsyetopz: you can pool imports like this

fn main() {
    println!("Welcome to Buggy Rock, Paper, Scissors!");

    // @xsyetopz: all of these are inferred, so we don't really need type annots
    let mut user_score = 0;
    let mut opponent_score = 0;
    let mut turns = 0;
    let mut weapon_frequency = [0; 3];

    loop {
        let weapon_choice = prompt_weapon(); // @xsyetopz: already infers 'char' type here
        // @xsyetopz: you can just match it directly
        let weapon = match weapon_choice {
            'r' => {
                weapon_frequency[Weapon::Rock as usize] += 1;
                Weapon::Rock
            }
            'p' => {
                weapon_frequency[Weapon::Paper as usize] += 1;
                Weapon::Paper
            }
            's' => {
                weapon_frequency[Weapon::Scissors as usize] += 1;
                Weapon::Scissors
            }
            _ => {
                println!("Thanks for playing.");
                println!("The score is {user_score} : {opponent_score} over {turns} games.");
                println!(
                    "Your favorite weapon was: {}",
                    get_favorite_weapon(weapon_frequency)
                );
                break;
            }
        };

        turns += 1;

        let opponent_weapon = generate_opponent_weapon();

        display_battle(&weapon, &opponent_weapon);

        // weapon, opponent_weapon -> check who wins
        // update user_score, opponent_score
        // @xsyetopz: again, type inference works here. in like... 99% of cases, you don't need `: Type`
        let win_state = check_win_state(&weapon, &opponent_weapon);
        match win_state {
            WinState::Win => {
                user_score += 1;
                println!("You win! {user_score} : {opponent_score}");
            }
            WinState::Lose => {
                opponent_score += 1;
                println!("You lose! {user_score} : {opponent_score}");
            }
            WinState::Tie => {
                println!("Tie! {user_score} : {opponent_score}");
            }
        }
    } // end of loop
}

fn prompt_weapon() -> char {
    loop {
        println!("Choose your weapon, rock (r), paper (p), scissors (s) or quit (q): ");
        let mut weapon = String::new();

        io::stdin()
            .read_line(&mut weapon)
            .expect("sorry, couldn't read");

        // @xsyetops: renamed because shadowing makes me poke my eyes out
        let weapon_lc = weapon.chars().nth(0).unwrap().to_ascii_lowercase();
        if "rpsq".contains(weapon_lc) {
            break weapon_lc;
        } else {
            println!("Please enter r, p, s, or q");
        }
    }
}

fn check_win_state(weapon1: &Weapon, weapon2: &Weapon) -> WinState {
    match (weapon1, weapon2) {
        (a, b) if a == b => return WinState::Tie,
        (Weapon::Rock, Weapon::Scissors) => return WinState::Win,
        (Weapon::Paper, Weapon::Rock) => return WinState::Win,
        (Weapon::Scissors, Weapon::Paper) => return WinState::Win,
        _ => return WinState::Lose,
    }
}

fn generate_opponent_weapon() -> Weapon {
    // 0, 1, 2
    let rnd_num = rand::rng().random_range(0..=2);
    match rnd_num {
        0 => Weapon::Rock,
        1 => Weapon::Paper,
        _ => Weapon::Scissors,
    }
}

const fn get_favorite_weapon(weapon_frequency: [usize; 3]) -> Weapon {
    let mut highest_number_index = 0;
    // @xsyetops: unrolled loop so i could make it const fn
    if weapon_frequency[1] > weapon_frequency[highest_number_index] {
        highest_number_index = 1;
    }
    if weapon_frequency[2] > weapon_frequency[highest_number_index] {
        highest_number_index = 2;
    }
    match highest_number_index {
        0 => Weapon::Rock,
        1 => Weapon::Paper,
        _ => Weapon::Scissors,
    }
}

fn display_battle(weapon1: &Weapon, weapon2: &Weapon) {
    println!("🤜{weapon1} ...{weapon2} 🤛");
}

#[derive(Debug)]
enum WinState {
    Win,
    Lose,
    Tie,
}

#[derive(PartialEq, Debug)]
enum Weapon {
    Rock = 0,
    Paper = 1,
    Scissors = 2,
}

impl fmt::Display for Weapon {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // @xsyetops: really didn't need the _emoji bit
        match self {
            Self::Rock => write!(f, "🪨"),
            Self::Paper => write!(f, "📜"),
            Self::Scissors => write!(f, "✂️"),
        }
    }
}
