use crate::helpers::*;
use crate::ids::SILVERQUILL_APPRENTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Silverquill Apprentice: Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVERQUILL_APPRENTICE, "Silverquill Apprentice", "{W}{B}", &["Human", "Warlock"], 2, 2)
        .with_ability(
            Ability::triggered(
                magecraft(),
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 0),
            )
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature gets +1/+0 until end of turn."),
        )
}
