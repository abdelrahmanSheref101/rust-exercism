use std::collections::HashMap;

#[derive(Debug)]
pub enum Category {
    Ones,
    Twos,
    Threes,
    Fours,
    Fives,
    Sixes,
    FullHouse,
    FourOfAKind,
    LittleStraight,
    BigStraight,
    Choice,
    Yacht,
}

type Dice = [u8; 5];

fn get_amount_of_num(dice: Dice, num: u8) -> u8 {
    let mut cntr: u8 = 0;
    for side in dice {
        if side == num {
            cntr += 1;
        }
    }
    cntr
}

fn build_map_of_dice(dice: Dice) -> HashMap<u8, u8> {
    let mut map = HashMap::new();
    for side in dice {
        *map.entry(side).or_insert(0) += 1;
    }
    map
}

pub fn score(dice: Dice, category: Category) -> u8 {
    match category {
        Category::Ones => get_amount_of_num(dice, 1),
        Category::Twos => get_amount_of_num(dice, 2) * 2,
        Category::Threes => get_amount_of_num(dice, 3) * 3,
        Category::Fours => get_amount_of_num(dice, 4) * 4,
        Category::Fives => get_amount_of_num(dice, 5) * 5,
        Category::Sixes => get_amount_of_num(dice, 6) * 6,
        Category::FullHouse => {
            let map = build_map_of_dice(dice);
            let mut counts: Vec<u8> = map.values().copied().collect();
            counts.sort_unstable();
            if counts == vec![2, 3] {
                dice.iter().sum()
            } else {
                0
            }
        }
        Category::FourOfAKind => build_map_of_dice(dice)
            .iter()
            .find(|(_, value)| **value >= 4)
            .map(|(key, _)| *key * 4)
            .unwrap_or(0),
        Category::LittleStraight => {
            let mut sorted = dice;
            sorted.sort_unstable();
            if sorted == [1, 2, 3, 4, 5] {
                30
            } else {
                0
            }
        }
        Category::BigStraight => {
            let mut sorted = dice;
            sorted.sort_unstable();
            if sorted == [2, 3, 4, 5, 6] {
                30
            } else {
                0
            }
        }
        Category::Choice => dice.iter().sum(),
        Category::Yacht => {
            if dice.iter().all(|&side| side == dice[0]) {
                50
            } else {
                0
            }
        }
    }
}
