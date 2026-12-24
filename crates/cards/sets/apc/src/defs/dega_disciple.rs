use crate::helpers::*;
use crate::ids::DEGA_DISCIPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dega Disciple: {B}, {T}: Target creature gets -2/-0 until end of turn.
// {R}, {T}: Target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEGA_DISCIPLE,
        "Dega Disciple",
        "{W}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("{B}, {T}: Target creature gets -2/-0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("{R}, {T}: Target creature gets +2/+0 until end of turn."),
    )
}
