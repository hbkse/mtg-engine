use crate::helpers::*;
use crate::ids::URABRASK_THE_HIDDEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Urabrask the Hidden: Creatures you control have haste.
// Creatures your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URABRASK_THE_HIDDEN,
        "Urabrask the Hidden",
        "{3}{R}{R}",
        &["Phyrexian", "Praetor"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: opponents_creatures(),
    }))
}
