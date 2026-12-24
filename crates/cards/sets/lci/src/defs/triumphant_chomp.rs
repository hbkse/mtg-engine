use crate::ids::TRIUMPHANT_CHOMP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triumphant Chomp: Triumphant Chomp deals damage to target creature equal to 2 or the greatest power among Dinosaurs you control, whichever is greater.
pub fn card() -> CardDefinition {
    let greatest = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::sorcery(TRIUMPHANT_CHOMP, "Triumphant Chomp", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::IfElse {
                condition: Box::new(Condition::AmountAtLeast {
                    amount: greatest(),
                    n: 2,
                }),
                then: Box::new(greatest()),
                otherwise: Box::new(Amount::Fixed(2)),
            },
        },
    )
}
