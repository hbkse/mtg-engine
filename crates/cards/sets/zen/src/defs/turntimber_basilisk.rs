use crate::helpers::*;
use crate::ids::TURNTIMBER_BASILISK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Turntimber Basilisk: Deathtouch
// Landfall — Whenever a land you control enters, you may have target creature block this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURNTIMBER_BASILISK,
        "Turntimber Basilisk",
        "{1}{G}{G}",
        &["Basilisk"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::must_block(Objects::Target(0), Objects::This)),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may have target creature block this creature this turn if able."),
    )
}
