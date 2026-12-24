use crate::helpers::*;
use crate::ids::CHO_ARRIM_LEGATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cho-Arrim Legate: If an opponent controls a Swamp and you control a Plains, you may cast this spell without paying its mana cost.
// Protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHO_ARRIM_LEGATE,
        "Cho-Arrim Legate",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    // Rule 118.9: an alternative cost of nothing.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{0}"),
        condition: Some(Condition::All(vec![
            one_exists(
                ObjectFilter::permanent()
                    .subtype("Swamp")
                    .opponent_controls(),
            ),
            you_control_one(ObjectFilter::permanent().subtype("Plains")),
        ])),
        additional: vec![],
        spend_only_mana_from: None,
    })
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
