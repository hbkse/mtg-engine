use crate::helpers::*;
use crate::ids::NANTUKO_DISCIPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Nantuko Disciple: {G}, {T}: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANTUKO_DISCIPLE,
        "Nantuko Disciple",
        "{3}{G}",
        &["Insect", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{G}, {T}: Target creature gets +2/+2 until end of turn."),
    )
}
