use crate::helpers::*;
use crate::ids::DRAG_TO_THE_ROOTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Drag to the Roots: Delirium — This spell costs {2} less to cast as long as there are four or more card types among cards in your graveyard.
// Destroy target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAG_TO_THE_ROOTS, "Drag to the Roots", "{2}{B}{G}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(delirium()),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
}
