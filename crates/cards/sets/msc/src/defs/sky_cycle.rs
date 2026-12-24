use crate::helpers::*;
use crate::ids::SKY_CYCLE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sky Cycle: Flying
// When this Vehicle enters, it deals X damage to up to one target creature, where X is twice the number of Vehicles you control.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKY_CYCLE, "Sky Cycle", "{4}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Scaled(
                        Box::new(count(
                            ObjectFilter::permanent().subtype("Vehicle").you_control(),
                        )),
                        2,
                    ),
                },
            )
            .with_text("When this Vehicle enters, it deals X damage to up to one target creature, where X is twice the number of Vehicles you control."),
        )
        .with_ability(Ability::crew(2))
}
