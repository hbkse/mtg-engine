use crate::helpers::*;
use crate::ids::SACRED_BOON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sacred Boon: Prevent the next 3 damage that would be dealt to target creature this turn. At the beginning of the next end step, put a +0/+1 counter on that creature for each 1 damage prevented this way.
pub fn card() -> CardDefinition {
    // Rule 615.5: "prevented this way" is what this spell's shield
    // prevented over the turn, counted once, by one delayed trigger.
    let prevented_this_way = Amount::SumEvents {
        event: EventFilter::new(EventKind::ShieldPrevented)
            .source(ObjectFilter::in_zone(FilterZone::Any).this()),
        window: Window::ThisTurn,
    };
    CardDefinition::instant(SACRED_BOON, "Sacred Boon", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            DamageShield::to(DamageTo::Target(0))
                .next(Amount::Fixed(3))
                .effect(),
            at_next_end_step(Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::power_toughness(0, 1),
                count: prevented_this_way,
            }),
        ]),
    )
}
