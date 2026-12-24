use crate::helpers::{creatures_you_control, plus_one_counter};
use crate::ids::HAAZDA_VIGILANTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Haazda Vigilante: Whenever this creature enters or attacks, put a +1/+1 counter on target creature you control with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAAZDA_VIGILANTE, "Haazda Vigilante", "{4}{W}", &["Giant", "Soldier"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(creatures_you_control().max_power(2))],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("Whenever this creature enters or attacks, put a +1/+1 counter on target creature you control with power 2 or less."),
        )
}
