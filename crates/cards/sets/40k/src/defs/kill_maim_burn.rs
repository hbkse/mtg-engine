use crate::ids::KILL_MAIM_BURN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kill! Maim! Burn!: Choose one or more —
// • Destroy target artifact.
// • Destroy target creature.
// • Kill! Maim! Burn! deals 3 damage to target player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KILL_MAIM_BURN, "Kill! Maim! Burn!", "{3}{B}{R}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::damage(3, DamageTo::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
