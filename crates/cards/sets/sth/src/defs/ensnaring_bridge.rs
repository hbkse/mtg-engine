use crate::helpers::*;
use crate::ids::ENSNARING_BRIDGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Ensnaring Bridge: Creatures with power greater than the number of cards in your hand can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENSNARING_BRIDGE, "Ensnaring Bridge", "{3}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            // "Greater than" N is N + 1 or more, N counted as it's checked.
            filter: ObjectFilter::creature().min_power_amount(Amount::Plus(
                Box::new(count(ObjectFilter::card_in_hand().you_control())),
                1,
            )),
            restriction: Restriction::CantAttack,
        }),
    )
}
