use crate::helpers::*;
use crate::ids::RIKKU_RESOURCEFUL_GUARDIAN;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rikku, Resourceful Guardian: Whenever you put one or more counters on a creature, until end of turn, that creature can't be blocked by creatures your opponents control.
// Steal — {1}, {T}: Move a counter from target creature an opponent controls onto target creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIKKU_RESOURCEFUL_GUARDIAN, "Rikku, Resourceful Guardian", "{2}{U}", &["Human", "Artificer"], 2, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each creature, whatever the kinds and
            // numbers of the counters put on it at once.
            Trigger::OneOrMoreOnEach(
                EventFilter::new(EventKind::CountersPut)
                    .by(Who::You)
                    .object(ObjectFilter::creature()),
            ),
            vec![],
            // Rule 509.1b.
            Effect::restrict(
                Objects::Triggering,
                Restriction::CantBeBlockedBy(opponents_creatures()),
            ),
        )
        .with_text("Whenever you put one or more counters on a creature, until end of turn, that creature can't be blocked by creatures your opponents control."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}"), Cost::Tap],
            vec![
                TargetSpec::object(opponents_creature()),
                TargetSpec::object(creatures_you_control()),
            ],
            // Rules 122.5 / 608.2d: a counter of any kind, chosen as it
            // resolves.
            Effect::MoveCounters {
                from: Objects::Target(0),
                to: Objects::Target(1),
                counter: None,
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("Steal — {1}, {T}: Move a counter from target creature an opponent controls onto target creature you control. Activate only as a sorcery."),
    )
}
