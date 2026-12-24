use crate::helpers::*;
use crate::ids::BEARER_OF_GLORY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Bearer of Glory: During your turn, this creature has first strike.
// {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEARER_OF_GLORY,
        "Bearer of Glory",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{4}{W}")], vec![], pump_team(1, 1))
            .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
