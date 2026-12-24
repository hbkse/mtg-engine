use crate::helpers::*;
use crate::ids::HIGH_MARKET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// High Market: {T}: Add {C}.
// {T}, Sacrifice a creature: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::land(HIGH_MARKET, "High Market")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("{T}, Sacrifice a creature: You gain 1 life."),
        )
}
