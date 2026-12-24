use crate::ids::SKARRGAN_PIT_SKULK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Skarrgan Pit-Skulk: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// Creatures with power less than this creature's power can't block it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKARRGAN_PIT_SKULK,
        "Skarrgan Pit-Skulk",
        "{G}",
        &["Human", "Warrior"],
        1,
        1,
    )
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
