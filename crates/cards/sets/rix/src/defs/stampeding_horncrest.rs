use crate::helpers::*;
use crate::ids::STAMPEDING_HORNCREST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stampeding Horncrest: This creature has haste as long as you control another Dinosaur.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAMPEDING_HORNCREST,
        "Stampeding Horncrest",
        "{4}{R}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Dinosaur").other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
}
