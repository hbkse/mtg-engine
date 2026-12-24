use crate::ids::RADIATING_LIGHTNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Radiating Lightning: Radiating Lightning deals 3 damage to target player and 1 damage to each creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RADIATING_LIGHTNING, "Radiating Lightning", "{3}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(3)),
                (
                    DamageTo::Each(ObjectFilter::creature().controlled_by_target(0)),
                    Amount::Fixed(1),
                ),
            ],
        )]),
    )
}
