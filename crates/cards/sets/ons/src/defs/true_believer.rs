use crate::ids::TRUE_BELIEVER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// True Believer: You have shroud. (You can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUE_BELIEVER,
        "True Believer",
        "{W}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Keyword::Shroud,
    ))))
}
