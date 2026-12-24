use crate::helpers::*;
use crate::ids::BLOODTALLOW_CANDLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bloodtallow Candle: {6}, {T}, Sacrifice this artifact: Target creature gets -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLOODTALLOW_CANDLE, "Bloodtallow Candle", "{1}").with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -5, -5),
        )
        .with_text(
            "{6}, {T}, Sacrifice this artifact: Target creature gets -5/-5 until end of turn.",
        ),
    )
}
