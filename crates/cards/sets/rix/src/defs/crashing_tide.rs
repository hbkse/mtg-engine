use crate::helpers::*;
use crate::ids::CRASHING_TIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crashing Tide: This spell has flash as long as you control a Merfolk.
// Return target creature to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRASHING_TIDE, "Crashing Tide", "{2}{U}")
        .with_ability(Ability::has_flash_as_long_as(control_at_least(
            ObjectFilter::permanent().subtype("Merfolk"),
            1,
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
