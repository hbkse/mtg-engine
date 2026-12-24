use crate::helpers::*;
use crate::ids::BITTERTHORN_NISSAS_ANIMUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::target::ObjectFilter;

// Bitterthorn, Nissa's Animus: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1.
// Whenever equipped creature attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        BITTERTHORN_NISSAS_ANIMUS,
        "Bitterthorn, Nissa's Animus",
        "{3}",
    )
    .with_subtypes(&["Equipment"])
    .legendary()
    .with_ability(living_weapon())
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            may(search_basic_lands(1, CardDestination::BattlefieldTapped)),
        )
        .with_text("Whenever equipped creature attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
    .with_ability(Ability::equip("{3}"))
}
