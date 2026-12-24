use crate::ids::ROIL_ERUPTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Roil Eruption: Kicker {5}
// Roil Eruption deals 3 damage to any target. If this spell was kicked, it deals 5 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROIL_ERUPTION, "Roil Eruption", "{1}{R}")
        .with_ability(Ability::kicker("{5}"))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::IfElse {
                    condition: Box::new(Condition::Kicked),
                    then: Box::new(Amount::Fixed(5)),
                    otherwise: Box::new(Amount::Fixed(3)),
                },
            },
        )
}
