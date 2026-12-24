use crate::helpers::*;
use crate::ids::DUELIST_OF_DEEP_FAITH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Duelist of Deep Faith: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// During your turn, this creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUELIST_OF_DEEP_FAITH,
        "Duelist of Deep Faith",
        "{1}{W}",
        &["Phyrexian", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::toxic(1))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
