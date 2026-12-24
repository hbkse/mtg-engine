use crate::ids::OVERWHELMING_SURGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Overwhelming Surge: Choose one or both —
// • Overwhelming Surge deals 3 damage to target creature.
// • Destroy target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERWHELMING_SURGE, "Overwhelming Surge", "{2}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::damage(3, 0)),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .not_type(CardType::Creature),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
