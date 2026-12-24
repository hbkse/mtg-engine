use crate::helpers::*;
use crate::ids::EAGER_FIRST_YEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eager First-Year: Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EAGER_FIRST_YEAR,
        "Eager First-Year",
        "{1}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(magecraft(), vec![], Effect::pump_self(1, 0)).with_text(
            "Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0 until end of turn.",
        ),
    )
}
