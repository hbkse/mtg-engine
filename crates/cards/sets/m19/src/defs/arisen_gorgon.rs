use crate::helpers::*;
use crate::ids::ARISEN_GORGON;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Arisen Gorgon: This creature has deathtouch as long as you control a Liliana planeswalker. (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARISEN_GORGON,
        "Arisen Gorgon",
        "{1}{B}{B}",
        &["Zombie", "Gorgon"],
        3,
        3,
    )
    .with_ability(self_static(
        you_control_one(planeswalker().subtype("Liliana").you_control()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
}
