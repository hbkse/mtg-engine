use crate::helpers::*;
use crate::ids::FORTITUDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fortitude: Enchant creature
// Sacrifice a Forest: Regenerate enchanted creature.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FORTITUDE, "Fortitude", "{1}{G}", ObjectFilter::creature())
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Forest").you_control(),
                )],
                vec![],
                Effect::regenerate(Objects::Attached),
            )
            .with_text("Sacrifice a Forest: Regenerate enchanted creature."),
        )
        .with_ability(aura_returns_to_hand())
}
