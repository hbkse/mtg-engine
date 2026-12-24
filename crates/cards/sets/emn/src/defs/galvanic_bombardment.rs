use crate::helpers::*;
use crate::ids::GALVANIC_BOMBARDMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Galvanic Bombardment: Galvanic Bombardment deals X damage to target creature, where X is 2 plus the number of cards named Galvanic Bombardment in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALVANIC_BOMBARDMENT, "Galvanic Bombardment", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Plus(
                Box::new(count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .named("Galvanic Bombardment"),
                )),
                2,
            ),
        },
    )
}
