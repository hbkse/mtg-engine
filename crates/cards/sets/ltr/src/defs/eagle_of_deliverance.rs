use crate::helpers::*;
use crate::ids::EAGLE_OF_DELIVERANCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eagle of Deliverance: Flying
// When this creature enters, put an indestructible counter on another target creature you control. Draw a card if that creature's power is 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EAGLE_OF_DELIVERANCE, "Eagle of Deliverance", "{4}{W}{W}", &["Bird", "Soldier"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control().other()],
                Effect::seq(vec![
                    put_counters(Objects::Target(0), named("indestructible"), 1),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().max_power(2),
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("When this creature enters, put an indestructible counter on another target creature you control. Draw a card if that creature's power is 2 or less."),
        )
}
