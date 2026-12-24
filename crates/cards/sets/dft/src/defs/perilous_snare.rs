use crate::helpers::*;
use crate::ids::PERILOUS_SNARE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Perilous Snare: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this artifact enters, exile target nonland permanent an opponent controls until this artifact leaves the battlefield.
// Max speed — {T}: Put a +1/+1 counter on target creature or Vehicle you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PERILOUS_SNARE, "Perilous Snare", "{2}{W}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .opponent_controls(),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this artifact enters, exile target nonland permanent an opponent controls until this artifact leaves the battlefield."),
        )
        .with_ability(Ability::max_speed(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::object(creature_or_vehicle().you_control())],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("Max speed — {T}: Put a +1/+1 counter on target creature or Vehicle you control. Activate only as a sorcery."),
        ))
}
