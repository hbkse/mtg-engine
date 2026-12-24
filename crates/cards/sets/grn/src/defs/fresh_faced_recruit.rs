use crate::helpers::*;
use crate::ids::FRESH_FACED_RECRUIT;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Fresh-Faced Recruit: During your turn, this creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRESH_FACED_RECRUIT,
        "Fresh-Faced Recruit",
        "{1}{R/W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(FirstStrike)),
        },
    ))
}
