use crate::ids::SALTFIELD_RECLUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Saltfield Recluse: {T}: Target creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALTFIELD_RECLUSE,
        "Saltfield Recluse",
        "{2}{W}",
        &["Human", "Rebel", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("{T}: Target creature gets -2/-0 until end of turn."),
    )
}
