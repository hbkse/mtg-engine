use crate::helpers::*;
use crate::ids::ARCANE_ENCYCLOPEDIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Arcane Encyclopedia: {3}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARCANE_ENCYCLOPEDIA, "Arcane Encyclopedia", "{3}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(vec![mana("{3}"), Cost::Tap], vec![], Effect::draw(1))
                .with_text("{3}, {T}: Draw a card."),
        )
}
