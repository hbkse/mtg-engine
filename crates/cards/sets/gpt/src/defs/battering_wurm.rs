use crate::ids::BATTERING_WURM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Battering Wurm: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// Creatures with power less than this creature's power can't block it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTERING_WURM, "Battering Wurm", "{6}{G}", &["Wurm"], 4, 3)
        .with_ability(Ability::bloodthirst(1))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            // Rule 509.1b: power below this creature's power, as it is now.
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
                Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    -1,
                ),
            )),
        }))
}
