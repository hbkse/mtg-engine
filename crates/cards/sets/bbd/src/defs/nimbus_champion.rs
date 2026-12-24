use crate::helpers::count;
use crate::ids::NIMBUS_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nimbus Champion: Flying
// Whenever this creature attacks, you may return target creature to its owner's hand if that creature's power is less than or equal to the number of Warriors your team controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBUS_CHAMPION,
        "Nimbus Champion",
        "{5}{U}",
        &["Avatar", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().max_power_amount(count(
                            ObjectFilter::permanent().subtype("Warrior").you_control(),
                        )),
                    },
                    Effect::ReturnToHand(Objects::Target(0)),
                )),
            },
        )
        .with_text("Whenever this creature attacks, you may return target creature to its owner's hand if that creature's power is less than or equal to the number of Warriors your team controls."),
    )
}
