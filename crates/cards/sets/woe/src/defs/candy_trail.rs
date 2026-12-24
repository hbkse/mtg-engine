use crate::helpers::*;
use crate::ids::CANDY_TRAIL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Candy Trail: When this artifact enters, scry 2.
// {2}, {T}, Sacrifice this artifact: You gain 3 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CANDY_TRAIL, "Candy Trail", "{1}")
        .with_subtypes(&["Food", "Clue"])
        .with_ability(
            Ability::when_enters(Effect::scry(2)).with_text("When this artifact enters, scry 2."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life and draw a card."),
        )
}
