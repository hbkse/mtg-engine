use crate::helpers::*;
use crate::ids::TUKNIR_DEATHLOCK;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tuknir Deathlock: Flying
// {R}{G}, {T}: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUKNIR_DEATHLOCK,
        "Tuknir Deathlock",
        "{R}{R}{G}{G}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{R}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{R}{G}, {T}: Target creature gets +2/+2 until end of turn."),
    )
}
