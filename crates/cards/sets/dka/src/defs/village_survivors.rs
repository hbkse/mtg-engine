use crate::helpers::*;
use crate::ids::VILLAGE_SURVIVORS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Village Survivors: Vigilance
// Fateful hour — As long as you have 5 or less life, other creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_SURVIVORS,
        "Village Survivors",
        "{4}{G}",
        &["Human"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::as_long_as(
        fateful_hour(),
        StaticAbility::GrantAbility {
            filter: creatures_you_control().other(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
}
