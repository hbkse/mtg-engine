use crate::ids::MIZZIUM_MEDDLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Mizzium Meddler: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, you may change a target of target spell or ability to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIZZIUM_MEDDLER,
        "Mizzium Meddler",
        "{2}{U}",
        &["Vedalken", "Wizard"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::spell()),
                TargetFilter::stack_ability(ControllerFilter::Any),
            ]))],
            Effect::Optional {
                effect: Box::new(Effect::ChangeATargetTo {
                    target: Objects::Target(0),
                    to: Objects::This,
                }),
            },
        )
        .with_text("When this creature enters, you may change a target of target spell or ability to this creature."),
    )
}
