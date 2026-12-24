use crate::helpers::*;
use crate::ids::INSTANT_RAMEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Instant Ramen: Flash
// When this artifact enters, draw a card.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INSTANT_RAMEN, "Instant Ramen", "{2}")
        .with_subtypes(&["Food"])
        .with_keywords(&[Flash])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        )
}
