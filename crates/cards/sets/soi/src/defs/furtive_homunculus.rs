use crate::ids::FURTIVE_HOMUNCULUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Furtive Homunculus: Skulk (This creature can't be blocked by creatures with greater power.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURTIVE_HOMUNCULUS,
        "Furtive Homunculus",
        "{1}{U}",
        &["Homunculus"],
        2,
        1,
    )
    .with_ability(Ability::skulk())
}
