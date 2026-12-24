use crate::ids::DAGGERSAIL_AERONAUT;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Daggersail Aeronaut: During your turn, this creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAGGERSAIL_AERONAUT,
        "Daggersail Aeronaut",
        "{3}{R}",
        &["Goblin"],
        3,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
}
