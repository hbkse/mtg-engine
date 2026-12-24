use crate::ids::HEKMA_SENTINELS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hekma Sentinels: Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEKMA_SENTINELS,
        "Hekma Sentinels",
        "{2}{U}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::discards(Who::You), vec![], Effect::pump_self(1, 1)).with_text(
            "Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn.",
        ),
    )
}
