fn main() {
    println!("Hello, world!");
}

#[derive(Debug, Clone, Copy)]
pub enum CardType {
    Land,
    NonLand,
}

struct Deck {
    pub items: Vec<CardType>
}

impl Deck {
    pub fn new(land_count: u32, non_land_count: u32) -> Self {
        let mut lands     = vec![CardType::Land;    land_count     as usize];
        let mut non_lands = vec![CardType::NonLand; non_land_count as usize];

        let mut deck = Vec::new();
        deck.extend(lands);
        deck.extend(non_lands);

        Self {
            items: deck
        }
    }

    pub fn shuffle() {

    }

    pub fn pile_shuffle() {
        
    } 
}