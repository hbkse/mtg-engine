use crate::helpers::*;
use crate::ids::SILENT_CLEARING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Silent Clearing: {T}, Pay 1 life: Add {W} or {B}.
// {1}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(SILENT_CLEARING, "Silent Clearing")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::White, ManaType::Black],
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
