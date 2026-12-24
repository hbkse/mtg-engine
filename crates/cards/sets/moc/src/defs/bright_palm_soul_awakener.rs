use crate::ids::BRIGHT_PALM_SOUL_AWAKENER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bright-Palm, Soul Awakener: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Whenever this creature attacks, double the number of +1/+1 counters on target creature. That creature can't be blocked by creatures with power 2 or less this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHT_PALM_SOUL_AWAKENER,
        "Bright-Palm, Soul Awakener",
        "{1}{R}{G}{W}",
        &["Fox", "Shaman"],
        4,
        3,
    )
    .legendary()
    .with_backup(
        1,
        vec![
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::DoubleCounters {
                        on: Objects::Target(0),
                        counter: Some(CounterKind::PlusOnePlusOne),
                    },
                    Effect::restrict(
                        Objects::Target(0),
                        Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
                    ),
                ]),
            )
            .with_text("Whenever this creature attacks, double the number of +1/+1 counters on target creature. That creature can't be blocked by creatures with power 2 or less this turn."),
        ],
    )
}
