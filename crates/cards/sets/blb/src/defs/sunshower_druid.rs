use crate::helpers::*;
use crate::ids::SUNSHOWER_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunshower Druid: When this creature enters, put a +1/+1 counter on target creature and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSHOWER_DRUID,
        "Sunshower Druid",
        "{G}",
        &["Frog", "Druid"],
        0,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_life(1),
            ]),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature and you gain 1 life."),
    )
}
