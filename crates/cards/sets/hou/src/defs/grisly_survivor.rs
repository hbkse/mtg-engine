use crate::ids::GRISLY_SURVIVOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Grisly Survivor: Whenever you cycle or discard a card, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRISLY_SURVIVOR,
        "Grisly Survivor",
        "{2}{B}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::discards(Who::You), vec![], Effect::pump_self(2, 0)).with_text(
            "Whenever you cycle or discard a card, this creature gets +2/+0 until end of turn.",
        ),
    )
}
