use crate::helpers::*;
use crate::ids::NURTURING_PEATLAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Nurturing Peatland: {T}, Pay 1 life: Add {B} or {G}.
// {1}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(NURTURING_PEATLAND, "Nurturing Peatland")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Black, ManaType::Green],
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
