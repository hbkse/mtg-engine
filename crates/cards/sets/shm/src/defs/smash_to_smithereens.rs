use crate::ids::SMASH_TO_SMITHEREENS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smash to Smithereens: Destroy target artifact. Smash to Smithereens deals 3 damage to that artifact's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMASH_TO_SMITHEREENS, "Smash to Smithereens", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(3),
            },
        ]),
    )
}
