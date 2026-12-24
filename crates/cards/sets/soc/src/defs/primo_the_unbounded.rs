use crate::helpers::*;
use crate::ids::PRIMO_THE_UNBOUNDED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Primo, the Unbounded: Trample
// Primo enters with twice X +1/+1 counters on it.
// Whenever one or more creatures you control with base power 0 deal combat damage to a player, create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the damage dealt.
pub fn card() -> CardDefinition {
    // Rule 208.4b.
    let base_power_at_least = |min| Predicate::AmountForItAtLeast {
        amount: Box::new(Amount::Quantity {
            of: Objects::Affected,
            what: Quantity::BasePower,
        }),
        min,
    };
    CardDefinition::creature(
        PRIMO_THE_UNBOUNDED,
        "Primo, the Unbounded",
        "{X}{G}{G}{U}",
        &["Fractal", "Wolf"],
        0,
        0,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Scaled(Box::new(Amount::X), 2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            // Rules 510.2 / 603.2c: once for the player, for all the damage
            // dealt to them at the same time; those creatures are "them".
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true))
                    .source(
                        creatures_you_control()
                            .with(base_power_at_least(0))
                            .with(Predicate::Not(Box::new(base_power_at_least(1)))),
                    ),
            ),
            vec![],
            // "The damage dealt": what those creatures dealt that player in
            // this combat damage step, not what others did.
            fractal_with_counters(Amount::SumEvents {
                event: EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .with(EventPredicate::PlayerIs(PlayerRef::Triggering))
                    .source(
                        ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("them")),
                    ),
                window: Window::ThisStep,
            }),
        )
        .with_text("Whenever one or more creatures you control with base power 0 deal combat damage to a player, create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the damage dealt."),
    )
}
