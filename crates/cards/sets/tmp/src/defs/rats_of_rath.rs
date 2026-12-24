use crate::helpers::*;
use crate::ids::RATS_OF_RATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rats of Rath: {B}: Destroy target artifact, creature, or land you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RATS_OF_RATH, "Rats of Rath", "{1}{B}", &["Rat"], 2, 1).with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
                    .you_control(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}: Destroy target artifact, creature, or land you control."),
    )
}
