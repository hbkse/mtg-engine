use crate::helpers::*;
use crate::ids::SWORD_DANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sword Dancer: {W}{W}: Target attacking creature gets -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWORD_DANCER,
        "Sword Dancer",
        "{1}{W}",
        &["Human", "Rebel"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}")],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::pump(0, -1, 0),
        )
        .with_text("{W}{W}: Target attacking creature gets -1/-0 until end of turn."),
    )
}
