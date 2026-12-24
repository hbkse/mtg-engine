use crate::helpers::*;
use crate::ids::WATERLOGGED_GROVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Waterlogged Grove: {T}, Pay 1 life: Add {G} or {U}.
// {1}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(WATERLOGGED_GROVE, "Waterlogged Grove")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Green, ManaType::Blue],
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
