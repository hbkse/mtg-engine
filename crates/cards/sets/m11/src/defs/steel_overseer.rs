use crate::helpers::*;
use crate::ids::STEEL_OVERSEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Steel Overseer: {T}: Put a +1/+1 counter on each artifact creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEEL_OVERSEER,
        "Steel Overseer",
        "{2}",
        &["Construct"],
        1,
        1,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            plus_one_counter_on(Objects::Matching(
                ObjectFilter::creature()
                    .with(Predicate::Type(vec![Artifact]))
                    .you_control(),
            )),
        )
        .with_text("{T}: Put a +1/+1 counter on each artifact creature you control."),
    )
}
