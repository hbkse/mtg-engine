use crate::helpers::*;
use crate::ids::PRADESH_GYPSIES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pradesh Gypsies: {1}{G}, {T}: Target creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRADESH_GYPSIES,
        "Pradesh Gypsies",
        "{2}{G}",
        &["Human", "Nomad"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("{1}{G}, {T}: Target creature gets -2/-0 until end of turn."),
    )
}
