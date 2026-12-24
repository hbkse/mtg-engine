use crate::helpers::*;
use crate::ids::GUST_OF_WIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gust of Wind: This spell costs {2} less to cast if you control a creature with flying.
// Return target nonland permanent you don't control to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GUST_OF_WIND, "Gust of Wind", "{3}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(you_control_one(
                creatures_you_control().with_keyword(Keyword::Flying),
            )),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
