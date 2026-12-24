use crate::helpers::*;
use crate::ids::THRISS_NANTUKO_PRIMUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Thriss, Nantuko Primus: {G}, {T}: Target creature gets +5/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRISS_NANTUKO_PRIMUS,
        "Thriss, Nantuko Primus",
        "{5}{G}{G}",
        &["Insect", "Druid"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 5, 5),
        )
        .with_text("{G}, {T}: Target creature gets +5/+5 until end of turn."),
    )
}
