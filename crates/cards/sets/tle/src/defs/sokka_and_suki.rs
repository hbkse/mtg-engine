use crate::helpers::*;
use crate::ids::SOKKA_AND_SUKI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sokka and Suki: Whenever Sokka and Suki or another Ally you control enters, attach up to one target Equipment you control to that creature.
// Whenever an Equipment you control enters, create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOKKA_AND_SUKI,
        "Sokka and Suki",
        "{U}{R}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .subtype("Ally")
                        .you_control()
                        .other(),
                ]),
            ),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control())
                    .optional(),
            ],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Triggering,
            },
        )
        .with_text("Whenever Sokka and Suki or another Ally you control enters, attach up to one target Equipment you control to that creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Equipment").you_control()),
            vec![],
            create_ally(1),
        )
        .with_text("Whenever an Equipment you control enters, create a 1/1 white Ally creature token."),
    )
}
