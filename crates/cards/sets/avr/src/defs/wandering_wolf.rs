use crate::ids::WANDERING_WOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wandering Wolf: Creatures with power less than this creature's power can't block it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WANDERING_WOLF, "Wandering Wolf", "{1}{G}", &["Wolf"], 2, 1)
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
}
