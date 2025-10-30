use std::io;
use std::fmt;
use rand::Rng;

fn main() {
    println!("Welcome to Buggy Rock, Paper, Scissors!");

    let mut user_score: u32 = 0;
    let mut opponent_score: u32 = 0;
    let mut turns: u32= 0;
    let mut weapon_frequency: [usize; 3] = [0; 3];
   

    loop {
        let weapon_choice: char = prompt_weapon();
        let weapon: Weapon; 

        match weapon_choice {
        'r' => {
            weapon = Weapon::Rock;
            weapon_frequency[Weapon::Rock as usize] += 1;
        },
        'p' => {
            weapon = Weapon::Paper;
            weapon_frequency[Weapon::Paper as usize] += 1;
        },
        's' => {
            weapon = Weapon::Scissors;
            weapon_frequency[Weapon::Scissors as usize] += 1;
        },
        _ => {
            println!("Thanks for playing.");
            println!("The score is {user_score} : {opponent_score} over {turns} games.");
            println!("Your favorite weapon was: {}", get_favorite_weapon(weapon_frequency));
            break;
        }
        }

        turns += 1;

        let opponent_weapon = generate_opponent_weapon();
        
        display_battle(&weapon, &opponent_weapon);

        // weapon, opponent_weapon -> check who wins
        // update user_score, opponent_score
        let win_state: WinState = check_win_state(&weapon, &opponent_weapon);
        
        match win_state {
            WinState::Win => {
                user_score += 1;
                println!("You win! {user_score} : {opponent_score}");
            },
            WinState::Lose => {
                opponent_score += 1;
                println!("You lose! {user_score} : {opponent_score}");
            },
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

        io::stdin().
            read_line(&mut weapon).expect("sorry, couldn't read");

        let weapon = weapon.chars().nth(0).unwrap().to_ascii_lowercase();
        if "rpsq".contains(weapon)  {
            break weapon;
        }
        else {
            println!("Please enter r, p, s, or q");
        }
    }
}

fn check_win_state(weapon1: &Weapon, weapon2: &Weapon) -> WinState {
    match (weapon1, weapon2) {
        (a,b) if a == b => {return WinState::Tie},
        (Weapon::Rock, Weapon::Scissors) => {return WinState::Win},
        (Weapon::Paper, Weapon::Rock) => {return WinState::Win},
        (Weapon::Scissors, Weapon::Paper) => {return WinState::Win},
        _ => {return WinState::Lose},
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

fn get_favorite_weapon(weapon_frequency: [usize; 3]) -> Weapon {
    let mut highest_number_index = 0;
    for i in 0..weapon_frequency.len() {
        if weapon_frequency[i] > weapon_frequency[highest_number_index] {
            highest_number_index = i;
        }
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

#[derive(PartialEq)]
#[derive(Debug)]
enum Weapon {
    Rock, // 0
    Paper, // 1
    Scissors, // 2
}

impl fmt::Display for Weapon {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut _emoji: String = String::from("❔");
        match self {
            Weapon::Rock => {_emoji = String::from(" 🪨 ")},
            Weapon::Paper => {_emoji = String::from(" 📜")},
            Weapon::Scissors => {_emoji = String::from(" ✂️ ")},
        }
        write!(f, "{}", _emoji)
    }
}
