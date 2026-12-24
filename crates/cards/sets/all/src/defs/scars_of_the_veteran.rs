use crate::helpers::ice_age::pitch;
use crate::helpers::*;
use crate::ids::SCARS_OF_THE_VETERAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Scars of the Veteran: You may exile a white card from your hand rather than pay this spell's mana cost.
// Prevent the next 7 damage that would be dealt to any target this turn. If it's a creature, put a +0/+1 counter on it for each 1 damage prevented this way at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Rule 615.5: "prevented this way" is what this spell's shield prevented
    // over the turn, counted once, by one delayed trigger.
    let prevented_this_way = Amount::SumEvents {
        event: EventFilter::new(EventKind::ShieldPrevented)
            .source(ObjectFilter::in_zone(FilterZone::Any).this()),
        window: Window::ThisTurn,
    };
    CardDefinition::instant(SCARS_OF_THE_VETERAN, "Scars of the Veteran", "{4}{W}")
        .with_ability(pitch(Color::White, 0))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                DamageShield::to(DamageTo::Target(0))
                    .next(Amount::Fixed(7))
                    .effect(),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature(),
                    },
                    at_next_end_step(Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::power_toughness(0, 1),
                        count: prevented_this_way,
                    }),
                ),
            ]),
        )
}
