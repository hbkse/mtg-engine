use crate::ids::OROCHI_SUSTAINER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Green;

// Orochi Sustainer: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OROCHI_SUSTAINER,
        "Orochi Sustainer",
        "{1}{G}",
        &["Snake", "Shaman"],
        1,
        2,
    )
    .with_ability(Ability::tap_for_mana(Green))
}
