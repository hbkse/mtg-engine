use crate::helpers::*;
use crate::ids::SUBMERGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Submerge: If an opponent controls a Forest and you control an Island, you may cast this spell without paying its mana cost.
// Put target creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUBMERGE, "Submerge", "{4}{U}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::All(vec![
                one_exists(
                    ObjectFilter::permanent()
                        .subtype("Forest")
                        .controlled_by(ControllerFilter::Opponent),
                ),
                one_exists(ObjectFilter::permanent().subtype("Island").you_control()),
            ])),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
}
