use crate::helpers::{count, creatures_you_control, plus_one_counter_on};
use crate::ids::JET_FREEDOM_FIGHTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jet, Freedom Fighter: When Jet enters, he deals damage equal to the number of creatures you control to target creature an opponent controls.
// When Jet dies, put a +1/+1 counter on each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JET_FREEDOM_FIGHTER,
        "Jet, Freedom Fighter",
        "{2}{R/W}{R/W}{R/W}",
        &["Human", "Rebel", "Ally"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creatures_you_control()),
            },
        )
        .with_text("When Jet enters, he deals damage equal to the number of creatures you control to target creature an opponent controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("When Jet dies, put a +1/+1 counter on each of up to two target creatures."),
    )
}
