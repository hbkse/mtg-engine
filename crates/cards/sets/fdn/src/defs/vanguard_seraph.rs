use crate::ids::VANGUARD_SERAPH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vanguard Seraph: Flying. Whenever you gain life for the first time each turn, surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VANGUARD_SERAPH,
        "Vanguard Seraph",
        "{3}{W}",
        &["Angel", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::gains_life(Who::You, true),
        vec![],
        Effect::surveil(1),
    ).with_text("Whenever you gain life for the first time each turn, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"))
}
