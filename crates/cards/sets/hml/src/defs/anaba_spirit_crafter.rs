use crate::ids::ANABA_SPIRIT_CRAFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Anaba Spirit Crafter: Minotaur creatures get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANABA_SPIRIT_CRAFTER,
        "Anaba Spirit Crafter",
        "{2}{R}{R}",
        &["Minotaur", "Shaman"],
        1,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Minotaur"),
        1,
        0,
    ))
}
