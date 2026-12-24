use crate::helpers::*;
use crate::ids::SPARRING_CONSTRUCT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sparring Construct: When this creature dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARRING_CONSTRUCT,
        "Sparring Construct",
        "{1}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature dies, put a +1/+1 counter on target creature you control."),
    )
}
