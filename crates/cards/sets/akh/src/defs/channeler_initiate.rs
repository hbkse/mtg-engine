use crate::helpers::*;
use crate::ids::CHANNELER_INITIATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Channeler Initiate: When this creature enters, put three -1/-1 counters on target creature you control.
// {T}, Remove a -1/-1 counter from this creature: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANNELER_INITIATE,
        "Channeler Initiate",
        "{1}{G}",
        &["Human", "Druid"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 3),
        )
        .with_text(
            "When this creature enters, put three -1/-1 counters on target creature you control.",
        ),
    )
    .with_ability(Ability::mana_ability(
        vec![
            Cost::Tap,
            Cost::RemoveCounters {
                counter: CounterKind::MinusOneMinusOne,
                count: 1,
            },
        ],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
