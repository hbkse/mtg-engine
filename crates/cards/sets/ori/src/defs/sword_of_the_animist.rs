use crate::helpers::*;
use crate::ids::SWORD_OF_THE_ANIMIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sword of the Animist: Equipped creature gets +1/+1.
// Whenever equipped creature attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SWORD_OF_THE_ANIMIST, "Sword of the Animist", "{2}", "{2}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::Optional {
                    effect: Box::new(search_basic_lands(1, CardDestination::BattlefieldTapped)),
                },
            )
            .with_text("Whenever equipped creature attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
