use crate::ids::FLAMEBLADE_ADEPT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Flameblade Adept: Menace
// Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEBLADE_ADEPT,
        "Flameblade Adept",
        "{R}",
        &["Jackal", "Warrior"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(Trigger::discards(Who::You), vec![], Effect::pump_self(1, 0)).with_text(
            "Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn.",
        ),
    )
}
