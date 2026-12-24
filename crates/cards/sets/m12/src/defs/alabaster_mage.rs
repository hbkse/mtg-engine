use crate::helpers::*;
use crate::ids::ALABASTER_MAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alabaster Mage: {1}{W}: Target creature you control gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABASTER_MAGE,
        "Alabaster Mage",
        "{1}{W}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("{1}{W}: Target creature you control gains lifelink until end of turn."),
    )
}
