use crate::helpers::*;
use crate::ids::SMASH_TO_DUST;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smash to Dust: Choose one —
// • Destroy target artifact.
// • Destroy target creature with defender.
// • Smash to Dust deals 1 damage to each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SMASH_TO_DUST, "Smash to Dust", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Defender),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
}
