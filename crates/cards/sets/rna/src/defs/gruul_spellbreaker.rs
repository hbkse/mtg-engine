use crate::helpers::*;
use crate::ids::GRUUL_SPELLBREAKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Gruul Spellbreaker: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Trample
// During your turn, you and this creature have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUUL_SPELLBREAKER,
        "Gruul Spellbreaker",
        "{1}{R}{G}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::riot())
    .with_keywords(&[Keyword::Trample])
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::you_have(Ability::Keyword(Keyword::Hexproof)),
    ))
}
