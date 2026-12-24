use crate::ids::PHYREXIAN_PLAGUELORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Plaguelord: {T}, Sacrifice this creature: Target creature gets -4/-4 until end of turn.
// Sacrifice a creature: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_PLAGUELORD,
        "Phyrexian Plaguelord",
        "{3}{B}{B}",
        &["Phyrexian", "Carrier"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -4, -4),
        )
        .with_text("{T}, Sacrifice this creature: Target creature gets -4/-4 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("Sacrifice a creature: Target creature gets -1/-1 until end of turn."),
    )
}
