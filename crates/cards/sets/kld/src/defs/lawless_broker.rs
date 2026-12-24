use crate::helpers::*;
use crate::ids::LAWLESS_BROKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lawless Broker: When this creature dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAWLESS_BROKER,
        "Lawless Broker",
        "{2}{B}",
        &["Aetherborn", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature dies, put a +1/+1 counter on target creature you control."),
    )
}
