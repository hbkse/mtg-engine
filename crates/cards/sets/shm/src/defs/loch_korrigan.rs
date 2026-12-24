use crate::helpers::*;
use crate::ids::LOCH_KORRIGAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Loch Korrigan: {U/B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOCH_KORRIGAN, "Loch Korrigan", "{3}{B}", &["Spirit"], 1, 1)
        .with_ability(
            Ability::activated(vec![mana("{U/B}")], vec![], Effect::pump_self(1, 1))
                .with_text("{U/B}: This creature gets +1/+1 until end of turn."),
        )
}
