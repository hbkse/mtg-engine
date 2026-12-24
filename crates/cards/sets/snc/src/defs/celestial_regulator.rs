use crate::helpers::*;
use crate::ids::CELESTIAL_REGULATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Celestial Regulator: Flying
// When this creature enters, choose target creature you don't control and tap it. If you control a creature with a counter on it, the chosen creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_REGULATOR,
        "Celestial Regulator",
        "{1}{W}{U}",
        &["Angel", "Advisor"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::when(
                    you_control_one(creatures_you_control().with_any_counter()),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ),
            ]),
        )
        .with_text("When this creature enters, choose target creature you don't control and tap it. If you control a creature with a counter on it, the chosen creature doesn't untap during its controller's next untap step."),
    )
}
