use crate::ids::MANIFOLD_MOUSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Manifold Mouse: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// At the beginning of combat on your turn, target Mouse you control gains your choice of double strike or trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANIFOLD_MOUSE,
        "Manifold Mouse",
        "{1}{R}",
        &["Mouse", "Soldier"],
        1,
        2,
    )
    .offspring("{2}")
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(ObjectFilter::permanent().you_control().subtype("Mouse"))],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target Mouse you control gains your choice of double strike or trample until end of turn."),
    )
}
