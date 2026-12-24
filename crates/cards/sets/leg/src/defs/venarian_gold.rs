use crate::helpers::*;
use crate::ids::VENARIAN_GOLD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Venarian Gold: Enchant creature
// When this Aura enters, tap enchanted creature and put X sleep counters on it.
// Enchanted creature doesn't untap during its controller's untap step if it has a sleep counter on it.
// At the beginning of the upkeep of enchanted creature's controller, remove a sleep counter from that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VENARIAN_GOLD,
        "Venarian Gold",
        "{X}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::Attached),
                Effect::PutCounters {
                    on: Objects::Attached,
                    counter: named("sleep"),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ValueOfX,
                    },
                },
            ]),
        )
        .with_text("When this Aura enters, tap enchanted creature and put X sleep counters on it."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached().with_counter(named("sleep")),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            Effect::RemoveCounters {
                from: Objects::Attached,
                counter: named("sleep"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, remove a sleep counter from that creature."),
    )
}
