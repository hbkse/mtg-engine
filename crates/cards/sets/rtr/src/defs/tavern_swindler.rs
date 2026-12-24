use crate::ids::TAVERN_SWINDLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tavern Swindler: {T}, Pay 3 life: Flip a coin. If you win the flip, you gain 6 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAVERN_SWINDLER,
        "Tavern Swindler",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLife(3)],
            vec![],
            Effect::flip_coin(Some(Effect::gain_life(6)), None),
        )
        .with_text("{T}, Pay 3 life: Flip a coin. If you win the flip, you gain 6 life."),
    )
}
