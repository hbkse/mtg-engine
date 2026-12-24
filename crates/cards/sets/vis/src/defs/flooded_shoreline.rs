use crate::helpers::*;
use crate::ids::FLOODED_SHORELINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flooded Shoreline: {U}{U}, Return two Islands you control to their owner's hand: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FLOODED_SHORELINE, "Flooded Shoreline", "{U}{U}").with_ability(
        Ability::activated(
            vec![
                mana("{U}{U}"),
                Cost::return_permanents(
                    ObjectFilter::permanent().subtype("Island").you_control(),
                    2,
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{U}{U}, Return two Islands you control to their owner's hand: Return target creature to its owner's hand."),
    )
}
