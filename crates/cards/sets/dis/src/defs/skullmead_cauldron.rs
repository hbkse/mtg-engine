use crate::ids::SKULLMEAD_CAULDRON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Skullmead Cauldron: {T}: You gain 1 life.
// {T}, Discard a card: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKULLMEAD_CAULDRON, "Skullmead Cauldron", "{4}")
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
                .with_text("{T}: You gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{T}, Discard a card: You gain 3 life."),
        )
}
