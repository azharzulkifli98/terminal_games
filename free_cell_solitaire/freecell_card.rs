/*
Implements card behaviors
*/

use std::fmt;

// constants
pub static RANKS: [char; 15] = ['-', 'A', '2', '3', '4', '5', '6', '7', '8', '9', 'T', 'J', 'Q', 'K', '+'];
static REDS: &str = "DH";
static BLACKS: &str = "SC";

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum MoveCategory {
    FreecellToFoundation,
    CascadeToFoundation,
    FreecellToCascade,
    CascadeToFreecell,
    CascadeToCascade
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct FreeCellCard {
    pub suit: char,
    pub rank: char
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct FreeCellMove {
    pub card: FreeCellCard,
    pub start_index: usize,
    pub end_index: usize,
    pub category: MoveCategory
}

fn is_opposite(front_card: &FreeCellCard, back_card: &FreeCellCard) -> bool {
    let suit_a: char = front_card.suit;
    let suit_b: char = back_card.suit;

    return (!REDS.contains(suit_a) && REDS.contains(suit_b)) ||
            (!BLACKS.contains(suit_a) && BLACKS.contains(suit_b));
}

fn is_rank_up(front_card: &FreeCellCard, back_card: &FreeCellCard) -> bool {
    let rank_a = front_card.rank;
    let rank_b = back_card.rank;
    let index_a = RANKS.iter().position(|&r| r == rank_a).unwrap();
    let index_b = RANKS.iter().position(|&r| r == rank_b).unwrap();

    return index_a == index_b + 1;
}

pub fn is_unordered(front_card: &FreeCellCard, back_card: &FreeCellCard) -> bool {
    let rank_a = front_card.rank;
    let rank_b = back_card.rank;
    let index_a = RANKS.iter().position(|&r| r == rank_a).unwrap();
    let index_b = RANKS.iter().position(|&r| r == rank_b).unwrap();

    return index_a < index_b;
}

pub fn is_foundation_valid(front_card: &FreeCellCard, back_card: &FreeCellCard) -> bool {
    return front_card.suit == back_card.suit && is_rank_up(&front_card, &back_card); 
}

pub fn is_cascade_valid(front_card: &FreeCellCard, back_card: &FreeCellCard) -> bool {
    return is_opposite(&front_card, &back_card) && is_rank_up(&back_card, &front_card); // order is reversed for cascades
}

impl fmt::Debug for FreeCellCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "{}{}", self.rank, self.suit);
    }
}

impl fmt::Display for FreeCellCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "{}{}", self.rank, self.suit);
    }
}

impl fmt::Debug for FreeCellMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.category {
            MoveCategory::FreecellToFoundation =>
                return write!(f, "{} (freecell -> foundation)", self.card),
            MoveCategory::CascadeToFoundation =>
                return write!(f, "{} (col {}    -> foundation)", self.card, self.start_index+1),
            MoveCategory::FreecellToCascade =>
                return write!(f, "{} (freecell -> col {})", self.card, self.end_index+1),
            MoveCategory::CascadeToFreecell =>
                return write!(f, "{} (col {}    -> freecell)", self.card, self.start_index+1),
            MoveCategory::CascadeToCascade =>
                write!(f, "{} (col {}    -> col {})", self.card, self.start_index+1, self.end_index+1)
        }
    }
}

impl fmt::Display for FreeCellMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.category {
            MoveCategory::FreecellToFoundation =>
                return write!(f, "{} (freecell -> foundation)", self.card),
            MoveCategory::CascadeToFoundation =>
                return write!(f, "{} (col {}    -> foundation)", self.card, self.start_index+1),
            MoveCategory::FreecellToCascade =>
                return write!(f, "{} (freecell -> col {})", self.card, self.end_index+1),
            MoveCategory::CascadeToFreecell =>
                return write!(f, "{} (col {}    -> freecell)", self.card, self.start_index+1),
            MoveCategory::CascadeToCascade =>
                write!(f, "{} (col {}    -> col {})", self.card, self.start_index+1, self.end_index+1)
        }
    }
}
