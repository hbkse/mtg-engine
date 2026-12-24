use crate::helpers::*;
use crate::ids::EXPEDITION_SKULKER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Expedition Skulker: This creature has deathtouch as long as you control another Rogue.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPEDITION_SKULKER,
        "Expedition Skulker",
        "{1}{B}",
        &["Vampire", "Rogue"],
        2,
        2,
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Rogue").other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
}
