use crate::helpers::*;
use crate::ids::RUNADI_BEHEMOTH_CALLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Runadi, Behemoth Caller: Whenever you cast a creature spell with mana value 5 or greater, that creature enters with X additional +1/+1 counters on it, where X is its mana value minus 4.
// Creatures you control with three or more +1/+1 counters on them have haste.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUNADI_BEHEMOTH_CALLER, "Runadi, Behemoth Caller", "{2}{G}", &["Cat", "Shaman"], 1, 3)
        .legendary()
        .with_ability(Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature).min_mana_value(5)),
            vec![],
            // Rules 614.1c, 608.2h: X is the spell's mana value (202.3e: with
            // the X chosen for it) as this resolves.
            Effect::EntersWithCounters {
                what: Objects::Triggering,
                filter: ObjectFilter::creature(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Plus(
                    Box::new(Amount::Quantity { of: Objects::Triggering, what: Quantity::ManaValue }),
                    -4,
                ),
            },
        ).with_text("Whenever you cast a creature spell with mana value 5 or greater, that creature enters with X additional +1/+1 counters on it, where X is its mana value minus 4."))
        .with_ability(Ability::grant(
            creatures_you_control().with_counters_at_least(CounterKind::PlusOnePlusOne, 3),
            Keyword::Haste,
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
