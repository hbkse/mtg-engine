use crate::helpers::*;
use crate::ids::SKYSHROUD_CUTTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Cutter: If you control a Forest, rather than pay this spell's mana cost, you may have each other player gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_CUTTER,
        "Skyshroud Cutter",
        "{3}{G}",
        &["Beast"],
        2,
        2,
    )
    // Rules 118.9 / 119.7.
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::default(),
        condition: Some(control_at_least(
            ObjectFilter::permanent().subtype("Forest"),
            1,
        )),
        additional: vec![Cost::OpponentGainsLife(5)],
        spend_only_mana_from: None,
    })
}
