use crate::helpers::*;
use crate::ids::SAPRAZZAN_LEGATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Saprazzan Legate: If an opponent controls a Mountain and you control an Island, you may cast this spell without paying its mana cost.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAPRAZZAN_LEGATE,
        "Saprazzan Legate",
        "{3}{U}",
        &["Merfolk", "Soldier"],
        1,
        3,
    )
    // Rule 118.9: an alternative cost.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{0}"),
        condition: Some(Condition::All(vec![
            one_exists(
                ObjectFilter::permanent()
                    .subtype("Mountain")
                    .controlled_by(ControllerFilter::Opponent),
            ),
            one_exists(ObjectFilter::permanent().subtype("Island").you_control()),
        ])),
        additional: vec![],
        spend_only_mana_from: None,
    })
    .with_keywords(&[Keyword::Flying])
}
