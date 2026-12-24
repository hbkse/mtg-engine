use crate::ids::PISTON_SLEDGE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Piston Sledge: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +3/+1.
// Equip—Sacrifice an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PISTON_SLEDGE, "Piston Sledge", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
        .with_ability(Ability::equip_with(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            "Sacrifice an artifact",
            false,
        ))
}
