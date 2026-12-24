use crate::helpers::*;
use crate::ids::ROBARAN_MERCENARIES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};

// Robaran Mercenaries: Vigilance
// This creature has all activated abilities of all legendary creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROBARAN_MERCENARIES,
        "Robaran Mercenaries",
        "{3}{W}",
        &["Human", "Mercenary"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    // Rule 613.1f: an ability-adding effect.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        creatures_you_control().supertype(Supertype::Legendary),
        false,
    )))
}
