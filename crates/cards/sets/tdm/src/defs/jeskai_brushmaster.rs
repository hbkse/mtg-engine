use crate::ids::JESKAI_BRUSHMASTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Jeskai Brushmaster: Double strike
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKAI_BRUSHMASTER,
        "Jeskai Brushmaster",
        "{1}{U}{R}{W}",
        &["Orc", "Monk"],
        2,
        4,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::prowess())
}
