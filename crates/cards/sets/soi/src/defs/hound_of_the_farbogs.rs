use crate::helpers::*;
use crate::ids::HOUND_OF_THE_FARBOGS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hound of the Farbogs: Delirium — This creature has menace as long as there are four or more card types among cards in your graveyard. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOUND_OF_THE_FARBOGS,
        "Hound of the Farbogs",
        "{4}{B}",
        &["Zombie", "Dog"],
        5,
        3,
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
