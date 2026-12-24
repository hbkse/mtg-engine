use crate::helpers::*;
use crate::ids::RUSHWOOD_LEGATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Rushwood Legate: If an opponent controls an Island and you control a Forest, you may cast this spell without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUSHWOOD_LEGATE,
        "Rushwood Legate",
        "{2}{G}",
        &["Dryad"],
        2,
        1,
    )
    // Rule 118.9: an alternative cost.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{0}"),
        condition: Some(Condition::All(vec![
            one_exists(
                ObjectFilter::permanent()
                    .subtype("Island")
                    .controlled_by(ControllerFilter::Opponent),
            ),
            one_exists(ObjectFilter::permanent().subtype("Forest").you_control()),
        ])),
        additional: vec![],
        spend_only_mana_from: None,
    })
}
