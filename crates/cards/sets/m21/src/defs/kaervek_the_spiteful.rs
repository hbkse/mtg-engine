use crate::ids::KAERVEK_THE_SPITEFUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kaervek, the Spiteful: Other creatures get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAERVEK_THE_SPITEFUL,
        "Kaervek, the Spiteful",
        "{2}{B}{B}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(ObjectFilter::creature().other(), -1, -1))
}
