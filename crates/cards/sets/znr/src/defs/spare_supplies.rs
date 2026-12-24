use crate::helpers::*;
use crate::ids::SPARE_SUPPLIES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spare Supplies: This artifact enters tapped.
// When this artifact enters, draw a card.
// {2}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPARE_SUPPLIES, "Spare Supplies", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
