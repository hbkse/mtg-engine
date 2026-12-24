use crate::ids::STRUCTURAL_DISTORTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Structural Distortion: Exile target artifact or land. Structural Distortion deals 2 damage to that permanent's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRUCTURAL_DISTORTION, "Structural Distortion", "{3}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
