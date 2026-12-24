use crate::ids::RUST_GOLIATH;
use mtg_engine_core::ability::Keyword::{Reach, Trample};
use mtg_engine_core::card::{CardDefinition, CardType};

// Rust Goliath: Prototype {3}{G}{G} — 3/5 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Reach, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUST_GOLIATH, "Rust Goliath", "{10}", &["Construct"], 10, 10)
        .also_type(CardType::Artifact)
        .with_prototype("{3}{G}{G}", 3, 5)
        .with_keywords(&[Reach, Trample])
}
