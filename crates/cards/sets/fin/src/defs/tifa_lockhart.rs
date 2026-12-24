use crate::helpers::landfall;
use crate::ids::TIFA_LOCKHART;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tifa Lockhart: Trample
// Landfall — Whenever a land you control enters, double Tifa Lockhart's power until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIFA_LOCKHART,
        "Tifa Lockhart",
        "{1}{G}",
        &["Human", "Monk"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::double_power(Objects::This))
            .with_text("Landfall — Whenever a land you control enters, double Tifa Lockhart's power until end of turn."),
    )
}
