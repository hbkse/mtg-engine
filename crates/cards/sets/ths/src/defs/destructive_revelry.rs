use crate::ids::DESTRUCTIVE_REVELRY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Destructive Revelry: Destroy target artifact or enchantment. Destructive Revelry deals 2 damage to that permanent's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESTRUCTIVE_REVELRY, "Destructive Revelry", "{R}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
