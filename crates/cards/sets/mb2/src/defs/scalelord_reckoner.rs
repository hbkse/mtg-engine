use crate::helpers::*;
use crate::ids::SCALELORD_RECKONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Scalelord Reckoner: Flying
// Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, destroy target nonland permanent that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALELORD_RECKONER,
        "Scalelord Reckoner",
        "{3}{W}{W}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(
                ObjectFilter::permanent().you_control().subtype("Dragon"),
                Who::Opponent,
            ),
            vec![TargetSpec::object(
                nonland_permanent().controlled_by(ControllerFilter::TriggeringPlayer),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, destroy target nonland permanent that player controls."),
    )
}
