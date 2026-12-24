use crate::helpers::*;
use crate::ids::SCEPTER_OF_EMPIRES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scepter of Empires: {T}: This artifact deals 1 damage to target player or planeswalker. It deals 3 damage instead if you control artifacts named Crown of Empires and Throne of Empires.
pub fn card() -> CardDefinition {
    let artifact_named = |name| ObjectFilter::permanent().with_type(Artifact).named(name);
    CardDefinition::artifact(SCEPTER_OF_EMPIRES, "Scepter of Empires", "{3}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            // "Instead": whether you control both is checked as it
            // resolves (608.2c).
            Effect::if_else(
                Condition::All(vec![
                    control_at_least(artifact_named("Crown of Empires"), 1),
                    control_at_least(artifact_named("Throne of Empires"), 1),
                ]),
                Effect::damage(3, 0),
                Effect::damage(1, 0),
            ),
        )
        .with_text("{T}: This artifact deals 1 damage to target player or planeswalker. It deals 3 damage instead if you control artifacts named Crown of Empires and Throne of Empires."),
    )
}
