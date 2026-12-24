use crate::helpers::*;
use crate::ids::HOBBITS_STING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hobbit's Sting: Hobbit's Sting deals X damage to target creature, where X is the number of creatures you control plus the number of Foods you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOBBITS_STING, "Hobbit's Sting", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            // Each count on its own: a creature that's a Food counts twice.
            amount: Amount::Minus(
                Box::new(count(creatures_you_control())),
                Box::new(Amount::Scaled(
                    Box::new(count(
                        ObjectFilter::permanent().you_control().subtype("Food"),
                    )),
                    -1,
                )),
            ),
        },
    )
}
