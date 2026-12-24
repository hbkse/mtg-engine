use crate::ids::SEISMIC_WAVE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seismic Wave: Seismic Wave deals 2 damage to any target and 1 damage to each nonartifact creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEISMIC_WAVE, "Seismic Wave", "{2}{R}").spell(
        vec![
            TargetSpec::any_target(),
            TargetSpec::opponent().separate_word(),
        ],
        Effect::seq(vec![Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(2)),
                (
                    DamageTo::Each(
                        ObjectFilter::creature()
                            .not_type(CardType::Artifact)
                            .controlled_by_target(1),
                    ),
                    Amount::Fixed(1),
                ),
            ],
        )]),
    )
}
