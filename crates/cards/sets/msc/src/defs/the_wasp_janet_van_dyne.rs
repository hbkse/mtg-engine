use crate::helpers::*;
use crate::ids::THE_WASP_JANET_VAN_DYNE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// The Wasp, Janet Van Dyne: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When The Wasp enters, she deals 4 damage to target tapped creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WASP_JANET_VAN_DYNE,
        "The Wasp, Janet Van Dyne",
        "{2}{W}",
        &["Human", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature().tapped(true))],
            Effect::damage(4, 0),
        )
        .with_text("When The Wasp enters, she deals 4 damage to target tapped creature an opponent controls."),
    )
}
