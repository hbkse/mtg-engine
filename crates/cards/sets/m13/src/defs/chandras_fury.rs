use crate::ids::CHANDRAS_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra's Fury: Chandra's Fury deals 4 damage to target player or planeswalker and 1 damage to each creature that player or that planeswalker's controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANDRAS_FURY, "Chandra's Fury", "{4}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(4)),
                (
                    DamageTo::Each(
                        ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                    ),
                    Amount::Fixed(1),
                ),
            ],
        )]),
    )
}
