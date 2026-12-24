use crate::helpers::*;
use crate::ids::HAGRA_SHARPSHOOTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hagra Sharpshooter: {4}{B}: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAGRA_SHARPSHOOTER,
        "Hagra Sharpshooter",
        "{2}{B}",
        &["Human", "Assassin", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("{4}{B}: Target creature gets -1/-1 until end of turn."),
    )
}
