use crate::helpers::*;
use crate::ids::CLEVER_LUMIMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Clever Lumimancer: Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEVER_LUMIMANCER,
        "Clever Lumimancer",
        "{W}",
        &["Human", "Wizard"],
        0,
        1,
    )
    .with_ability(
        Ability::triggered(magecraft(), vec![], Effect::pump_self(2, 2))
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +2/+2 until end of turn."),
    )
}
