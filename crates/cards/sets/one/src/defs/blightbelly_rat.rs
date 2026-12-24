use crate::ids::BLIGHTBELLY_RAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blightbelly Rat: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When this creature dies, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTBELLY_RAT,
        "Blightbelly Rat",
        "{1}{B}",
        &["Phyrexian", "Rat"],
        2,
        2,
    )
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::when_dies(Effect::Proliferate).with_text("When this creature dies, proliferate."),
    )
}
