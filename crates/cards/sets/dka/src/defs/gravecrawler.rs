use crate::helpers::*;
use crate::ids::GRAVECRAWLER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gravecrawler: This creature can't block.
// You may cast this card from your graveyard as long as you control a Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVECRAWLER, "Gravecrawler", "{B}", &["Zombie"], 2, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(Ability::CastFromGraveyardIf(you_control_one(
            ObjectFilter::permanent().subtype("Zombie"),
        )))
}
