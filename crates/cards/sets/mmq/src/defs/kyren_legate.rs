use crate::helpers::*;
use crate::ids::KYREN_LEGATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Kyren Legate: If an opponent controls a Plains and you control a Mountain, you may cast this spell without paying its mana cost.
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(KYREN_LEGATE, "Kyren Legate", "{1}{R}", &["Goblin"], 1, 1)
        .with_keywords(&[Keyword::Haste])
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::All(vec![
                one_exists(
                    ObjectFilter::permanent()
                        .subtype("Plains")
                        .opponent_controls(),
                ),
                you_control_one(ObjectFilter::permanent().subtype("Mountain")),
            ])),
            additional: vec![],
            spend_only_mana_from: None,
        })
}
