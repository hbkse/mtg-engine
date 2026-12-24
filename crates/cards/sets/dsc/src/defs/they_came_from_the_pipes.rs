use crate::helpers::*;
use crate::ids::THEY_CAME_FROM_THE_PIPES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// They Came from the Pipes: When this enchantment enters, manifest dread twice. (To manifest dread, look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// Whenever a face-down creature you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        THEY_CAME_FROM_THE_PIPES,
        "They Came from the Pipes",
        "{4}{U}",
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::manifest_dread(),
            Effect::manifest_dread(),
        ]))
        .with_text("When this enchantment enters, manifest dread twice."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().face_down(true)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a face-down creature you control enters, draw a card."),
    )
}
