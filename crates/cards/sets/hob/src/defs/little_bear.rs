use crate::helpers::*;
use crate::ids::LITTLE_BEAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Little Bear: Flash
// When this creature enters, untap another target creature you control. If that creature is a Bear, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LITTLE_BEAR, "Little Bear", "{2}{G}", &["Bear"], 3, 2)
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Bear"),
                        },
                        plus_one_counter(Objects::Target(0)),
                    ),
                ]),
            )
            .with_text("When this creature enters, untap another target creature you control. If that creature is a Bear, put a +1/+1 counter on it."),
        )
}
