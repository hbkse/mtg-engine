use crate::helpers::*;
use crate::ids::CETA_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ceta Sanctuary: At the beginning of your upkeep, if you control a red or green permanent, draw a card, then discard a card. If you control a red permanent and a green permanent, instead draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CETA_SANCTUARY, "Ceta Sanctuary", "{2}{U}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            // Rule 603.4: either colour of permanent.
            you_control_one(
                ObjectFilter::permanent()
                    .color(Color::Red)
                    .color(Color::Green),
            ),
            vec![],
            Effect::If {
                condition: Condition::All(vec![
                    you_control_one(ObjectFilter::permanent().color(Color::Red)),
                    you_control_one(ObjectFilter::permanent().color(Color::Green)),
                ]),
                then: Box::new(Effect::seq(vec![Effect::draw(2), discard(1)])),
                otherwise: Some(Box::new(Effect::seq(vec![Effect::draw(1), discard(1)]))),
            },
        )
        .with_text("At the beginning of your upkeep, if you control a red or green permanent, draw a card, then discard a card. If you control a red permanent and a green permanent, instead draw two cards, then discard a card."),
    )
}
