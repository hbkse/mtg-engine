use crate::ids::HOWLGEIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Howlgeist: Creatures with power less than this creature's power can't block it.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOWLGEIST, "Howlgeist", "{5}{G}", &["Spirit", "Wolf"], 4, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
                Amount::Minus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    Box::new(Amount::Fixed(1)),
                ),
            )),
        }))
        .with_ability(Ability::undying())
}
