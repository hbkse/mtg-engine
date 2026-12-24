use crate::ids::RINGWARDEN_OWL;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Ringwarden Owl: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RINGWARDEN_OWL,
        "Ringwarden Owl",
        "{3}{U}{U}",
        &["Bird"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::prowess())
}
