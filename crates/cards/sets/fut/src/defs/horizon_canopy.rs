use crate::helpers::*;
use crate::ids::HORIZON_CANOPY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Horizon Canopy: {T}, Pay 1 life: Add {G} or {W}.
// {1}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(HORIZON_CANOPY, "Horizon Canopy")
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Green, ManaType::White],
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Sacrifice this land: Draw a card."),
        )
}
