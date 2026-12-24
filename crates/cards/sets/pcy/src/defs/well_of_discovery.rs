use crate::helpers::*;
use crate::ids::WELL_OF_DISCOVERY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Well of Discovery: At the beginning of your end step, if you control no untapped lands, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WELL_OF_DISCOVERY, "Well of Discovery", "{6}").with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .tapped(false),
            ))),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "At the beginning of your end step, if you control no untapped lands, draw a card.",
        ),
    )
}
