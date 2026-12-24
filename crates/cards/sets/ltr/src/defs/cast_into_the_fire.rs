use crate::ids::CAST_INTO_THE_FIRE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cast into the Fire: Choose one —
// • Cast into the Fire deals 1 damage to each of up to two target creatures.
// • Exile target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAST_INTO_THE_FIRE, "Cast into the Fire", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::damage(1, DamageTo::EachTarget),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::exile(Objects::Target(0)),
        ),
    ])
}
