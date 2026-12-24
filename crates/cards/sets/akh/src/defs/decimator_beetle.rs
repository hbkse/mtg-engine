use crate::helpers::*;
use crate::ids::DECIMATOR_BEETLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Decimator Beetle: When this creature enters, put a -1/-1 counter on target creature you control.
// Whenever this creature attacks, remove a -1/-1 counter from target creature you control and put a -1/-1 counter on up to one target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DECIMATOR_BEETLE, "Decimator Beetle", "{3}{B}{G}", &["Insect"], 4, 5).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("When this creature enters, put a -1/-1 counter on target creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creature()).optional(),
            ],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
                put_counters(Objects::Target(1), CounterKind::MinusOneMinusOne, 1),
            ]),
        )
        .with_text("Whenever this creature attacks, remove a -1/-1 counter from target creature you control and put a -1/-1 counter on up to one target creature defending player controls."),
    )
}
