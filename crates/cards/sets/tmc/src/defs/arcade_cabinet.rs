use crate::helpers::*;
use crate::ids::ARCADE_CABINET;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arcade Cabinet: When this artifact enters, put a +1/+1 counter on each of up to four target creatures.
// {2}, {T}, Sacrifice a token: Double the number of each kind of counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARCADE_CABINET, "Arcade Cabinet", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().up_to(Amount::Fixed(4))],
                plus_one_counter_on(Objects::EachTarget),
            )
            .with_text("When this artifact enters, put a +1/+1 counter on each of up to four target creatures."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::permanent().you_control().token(true)),
                ],
                vec![TargetSpec::creature()],
                Effect::DoubleCounters {
                    on: Objects::Target(0),
                    counter: None,
                },
            )
            .with_text("{2}, {T}, Sacrifice a token: Double the number of each kind of counter on target creature."),
        )
}
