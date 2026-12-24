use crate::ids::STONESPLITTER_BOLT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stonesplitter Bolt: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Stonesplitter Bolt deals X damage to target creature or planeswalker. If this spell was bargained, it deals twice X damage to that permanent instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STONESPLITTER_BOLT, "Stonesplitter Bolt", "{X}{R}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::if_else(
                Condition::bargained(),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Scaled(Box::new(Amount::X), 2),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            ),
        )
}
