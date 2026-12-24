use crate::ids::SHADOWSTORM_VIZIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shadowstorm Vizier: Flying
// Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOWSTORM_VIZIER,
        "Shadowstorm Vizier",
        "{U}{B}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::discards(Who::You), vec![], Effect::pump_self(1, 1)).with_text(
            "Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn.",
        ),
    )
}
