use crate::helpers::*;
use crate::ids::UNHOLY_HEAT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Unholy Heat: Unholy Heat deals 2 damage to target creature or planeswalker.
// Delirium — Unholy Heat deals 6 damage instead if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNHOLY_HEAT, "Unholy Heat", "{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        // Checked as it resolves, while it's still on the stack (ruling).
        Effect::If {
            condition: delirium(),
            then: Box::new(Effect::damage(6, 0)),
            otherwise: Some(Box::new(Effect::damage(2, 0))),
        },
    )
}
