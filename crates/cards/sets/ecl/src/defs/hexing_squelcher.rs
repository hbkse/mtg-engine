use crate::helpers::*;
use crate::ids::HEXING_SQUELCHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hexing Squelcher: This spell can't be countered.
// Ward—Pay 2 life.
// Spells you control can't be countered.
// Other creatures you control have "Ward—Pay 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEXING_SQUELCHER,
        "Hexing Squelcher",
        "{1}{R}",
        &["Goblin", "Sorcerer"],
        2,
        2,
    )
    // Rule 604.5: works while it's a spell on the stack.
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::ward("", 2))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().you_control(),
    )))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::ward("", 2)),
    }))
}
