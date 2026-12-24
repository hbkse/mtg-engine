use crate::ids::LEECH_FANATIC;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Leech Fanatic: During your turn, this creature has lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEECH_FANATIC,
        "Leech Fanatic",
        "{1}{B}",
        &["Human", "Warlock"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        },
    ))
}
