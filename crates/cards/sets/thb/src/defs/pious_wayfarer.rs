use crate::helpers::*;
use crate::ids::PIOUS_WAYFARER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pious Wayfarer: Constellation — Whenever an enchantment you control enters, target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIOUS_WAYFARER,
        "Pious Wayfarer",
        "{W}",
        &["Human", "Scout"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("Constellation — Whenever an enchantment you control enters, target creature gets +1/+1 until end of turn."),
    )
}
