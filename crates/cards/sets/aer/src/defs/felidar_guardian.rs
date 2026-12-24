use crate::ids::FELIDAR_GUARDIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Felidar Guardian: When this creature enters, you may exile another target permanent you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELIDAR_GUARDIAN,
        "Felidar Guardian",
        "{3}{W}",
        &["Cat", "Beast"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent().you_control().other())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 400.7: the returned card is a new object.
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ])),
            },
        )
        .with_text("When this creature enters, you may exile another target permanent you control, then return that card to the battlefield under its owner's control."),
    )
}
