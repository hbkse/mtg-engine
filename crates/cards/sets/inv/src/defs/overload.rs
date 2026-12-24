use crate::ids::OVERLOAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Overload: Kicker {2}
// Destroy target artifact if its mana value is 2 or less. If this spell was kicked, destroy that artifact if its mana value is 5 or less instead.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    // Rule 608.2c: the mana value is judged as the spell resolves; any
    // artifact is a legal target.
    let destroy_if_at_most = |n: u32| {
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: artifact().max_mana_value(n),
            },
            Effect::Destroy(Objects::Target(0)),
        )
    };
    CardDefinition::instant(OVERLOAD, "Overload", "{R}")
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![TargetSpec::object(artifact())],
            Effect::if_else(
                Condition::Kicked,
                destroy_if_at_most(5),
                destroy_if_at_most(2),
            ),
        )
}
