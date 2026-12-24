use crate::helpers::*;
use crate::ids::DEEPWOOD_LEGATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Deepwood Legate: If an opponent controls a Forest and you control a Swamp, you may cast this spell without paying its mana cost.
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPWOOD_LEGATE,
        "Deepwood Legate",
        "{3}{B}",
        &["Shade"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
    // Rule 118.9: an alternative cost with no mana in it.
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::default(),
        condition: Some(Condition::All(vec![
            one_exists(
                ObjectFilter::permanent()
                    .subtype("Forest")
                    .opponent_controls(),
            ),
            you_control_one(ObjectFilter::permanent().subtype("Swamp")),
        ])),
        additional: vec![],
        spend_only_mana_from: None,
    })
}
