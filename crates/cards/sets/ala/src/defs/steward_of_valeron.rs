use crate::ids::STEWARD_OF_VALERON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Steward of Valeron: Vigilance
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEWARD_OF_VALERON,
        "Steward of Valeron",
        "{G}{W}",
        &["Human", "Druid", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
