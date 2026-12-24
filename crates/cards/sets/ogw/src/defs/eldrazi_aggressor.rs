use crate::helpers::*;
use crate::ids::ELDRAZI_AGGRESSOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Eldrazi Aggressor: Devoid (This card has no color.)
// This creature has haste as long as you control another colorless creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDRAZI_AGGRESSOR,
        "Eldrazi Aggressor",
        "{2}{R}",
        &["Eldrazi", "Drone"],
        2,
        3,
    )
    .devoid()
    .with_ability(Ability::as_long_as(
        you_control_one(creatures_you_control().colorless().other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
}
