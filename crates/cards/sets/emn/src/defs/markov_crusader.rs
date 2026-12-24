use crate::helpers::*;
use crate::ids::MARKOV_CRUSADER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Markov Crusader: Lifelink
// This creature has haste as long as you control another Vampire.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_CRUSADER,
        "Markov Crusader",
        "{4}{B}",
        &["Vampire", "Knight"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Vampire").other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
}
