use crate::helpers::*;
use crate::ids::SLASH_OF_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slash of Light: Slash of Light deals damage equal to the number of creatures you control plus the number of Equipment you control to target creature.
pub fn card() -> CardDefinition {
    // A creature that is also an Equipment counts in both numbers.
    let amount = Amount::Minus(
        Box::new(count(creatures_you_control())),
        Box::new(Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Equipment").you_control(),
            )),
            -1,
        )),
    );
    CardDefinition::instant(SLASH_OF_LIGHT, "Slash of Light", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount,
        },
    )
}
