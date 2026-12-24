use crate::helpers::*;
use crate::ids::PREDATION_STEWARD;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Predation Steward: This creature enters with two oil counters on it.
// {2}{G}, {T}, Remove an oil counter from this creature: Target creature gets +2/+2 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREDATION_STEWARD,
        "Predation Steward",
        "{1}{G}",
        &["Phyrexian", "Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(enters_with_oil(2))
    .with_ability(
        activated(
            vec![
                mana("{2}{G}"),
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                },
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
            true,
            false,
            None,
        )
        .with_text("{2}{G}, {T}, Remove an oil counter from this creature: Target creature gets +2/+2 until end of turn. Activate only as a sorcery."),
    )
}
