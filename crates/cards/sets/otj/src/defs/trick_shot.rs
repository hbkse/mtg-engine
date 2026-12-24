use crate::ids::TRICK_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trick Shot: Trick Shot deals 6 damage to target creature and 2 damage to up to one other target creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRICK_SHOT, "Trick Shot", "{4}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().token(true).other_than_target(0))
                .optional(),
        ],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(6)),
                (DamageTo::Target(1), Amount::Fixed(2)),
            ],
        ),
    )
}
