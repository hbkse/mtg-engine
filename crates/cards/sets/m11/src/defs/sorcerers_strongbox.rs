use crate::helpers::*;
use crate::ids::SORCERERS_STRONGBOX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sorcerer's Strongbox: {2}, {T}: Flip a coin. If you win the flip, sacrifice this artifact and draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SORCERERS_STRONGBOX, "Sorcerer's Strongbox", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            // Rule 705.2: a coin flip; nothing happens on a loss.
            Effect::flip_coin(
                Some(Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::draw(3),
                ])),
                None,
            ),
        )
        .with_text("{2}, {T}: Flip a coin. If you win the flip, sacrifice this artifact and draw three cards."),
    )
}
