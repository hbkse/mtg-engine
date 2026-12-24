use crate::helpers::*;
use crate::ids::ELIXIR_OF_VITALITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elixir of Vitality: This artifact enters tapped.
// {T}, Sacrifice this artifact: You gain 4 life.
// {8}, {T}, Sacrifice this artifact: You gain 8 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELIXIR_OF_VITALITY, "Elixir of Vitality", "{4}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(4),
            )
            .with_text("{T}, Sacrifice this artifact: You gain 4 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{8}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::gain_life(8),
            )
            .with_text("{8}, {T}, Sacrifice this artifact: You gain 8 life."),
        )
}
