use crate::helpers::*;
use crate::ids::ESCAPE_DETECTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Escape Detection: Freerunning—Return a blue creature you control to its owner's hand. (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Return target creature to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESCAPE_DETECTION, "Escape Detection", "{1}{U}{U}")
        .with_ability(Ability::freerunning_with(
            "",
            vec![Cost::return_permanents(
                creatures_you_control().color(Color::Blue),
                1,
            )],
        ))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
