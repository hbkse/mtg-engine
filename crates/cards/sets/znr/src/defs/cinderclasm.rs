use crate::ids::CINDERCLASM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cinderclasm: Kicker {R}
// Cinderclasm deals 1 damage to each creature. If it was kicked, it deals 2 damage to each creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CINDERCLASM, "Cinderclasm", "{1}{R}")
        .with_ability(Ability::kicker("{R}"))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::IfElse {
                    condition: Box::new(Condition::Kicked),
                    then: Box::new(Amount::Fixed(2)),
                    otherwise: Box::new(Amount::Fixed(1)),
                },
            },
        )
}
