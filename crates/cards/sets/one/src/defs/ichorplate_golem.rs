use crate::helpers::*;
use crate::ids::ICHORPLATE_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ichorplate Golem: Whenever a creature you control enters, if it has one or more oil counters on it, put an oil counter on it.
// Creatures you control with oil counters on them get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICHORPLATE_GOLEM,
        "Ichorplate Golem",
        "{3}",
        &["Phyrexian", "Golem"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_if(
            Trigger::enters(creatures_you_control()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::creature().with_counter(oil()),
            },
            vec![],
            put_counters(Objects::Triggering, oil(), 1),
        )
        .with_text("Whenever a creature you control enters, if it has one or more oil counters on it, put an oil counter on it."),
    )
    .with_ability(Ability::anthem(
        creatures_you_control().with_counter(oil()),
        1,
        1,
    ))
}
