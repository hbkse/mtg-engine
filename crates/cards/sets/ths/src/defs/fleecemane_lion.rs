use crate::ids::FLEECEMANE_LION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fleecemane Lion: {3}{G}{W}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it becomes monstrous.)
// As long as this creature is monstrous, it has hexproof and indestructible.
pub fn card() -> CardDefinition {
    let monstrous = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().monstrous(true),
    };
    CardDefinition::creature(FLEECEMANE_LION, "Fleecemane Lion", "{G}{W}", &["Cat"], 3, 3)
        .with_ability(Ability::monstrosity(1, "{3}{G}{W}"))
        .with_ability(Ability::as_long_as(
            monstrous(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
        .with_ability(Ability::as_long_as(
            monstrous(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
            },
        ))
}
