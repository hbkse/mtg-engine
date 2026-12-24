use crate::helpers::*;
use crate::ids::RIDDLEMASTER_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Riddlemaster Sphinx: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, you may return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDDLEMASTER_SPHINX,
        "Riddlemaster Sphinx",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target creature an opponent controls to its owner's hand."),
    )
}
