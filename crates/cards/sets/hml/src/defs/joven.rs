use crate::helpers::*;
use crate::ids::JOVEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Joven: {R}{R}{R}, {T}: Destroy target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JOVEN, "Joven", "{3}{R}{R}", &["Human", "Rogue"], 3, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{R}{R}{R}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_type(CardType::Creature),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{R}{R}{R}, {T}: Destroy target noncreature artifact."),
        )
}
