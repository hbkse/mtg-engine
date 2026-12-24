use crate::helpers::*;
use crate::ids::GIANTS_IRE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Giant's Ire: Giant's Ire deals 4 damage to target player or planeswalker. If you control a Giant, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIANTS_IRE, "Giant's Ire", "{3}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Giant"])
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![
                Effect::damage(4, 0),
                // Rule 109.2: any Giant permanent counts.
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Giant")),
                    Effect::draw(1),
                ),
            ]),
        )
}
