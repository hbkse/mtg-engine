use crate::helpers::*;
use crate::ids::COSMIC_HUNGER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cosmic Hunger: Target creature you control deals damage equal to its power to another target creature, planeswalker, or battle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COSMIC_HUNGER, "Cosmic Hunger", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Planeswalker, CardType::Battle])
                    .other_than_target(0),
            ),
        ],
        deals_its(0, 1, Quantity::Power),
    )
}
