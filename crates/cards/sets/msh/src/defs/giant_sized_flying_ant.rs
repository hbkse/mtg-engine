use crate::helpers::*;
use crate::ids::GIANT_SIZED_FLYING_ANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Giant-Sized Flying Ant: Flash
// Flying
// When this creature enters, choose one —
// • Tap target nonland permanent.
// • Untap target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_SIZED_FLYING_ANT,
        "Giant-Sized Flying Ant",
        "{3}{U}",
        &["Insect"],
        3,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::Tap(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::Untap(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Tap target nonland permanent.\n• Untap target nonland permanent."),
    )
}
