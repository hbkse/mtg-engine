use crate::helpers::*;
use crate::ids::YUAN_SHAO_THE_INDECISIVE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Yuan Shao, the Indecisive: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Each creature you control can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUAN_SHAO_THE_INDECISIVE,
        "Yuan Shao, the Indecisive",
        "{4}{R}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control(),
        restriction: Restriction::MaxBlockers(1),
    }))
}
