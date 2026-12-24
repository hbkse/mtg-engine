use crate::helpers::*;
use crate::ids::SETTLEMENT_BLACKSMITH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Settlement Blacksmith: When this creature enters, if you control an Equipment, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETTLEMENT_BLACKSMITH,
        "Settlement Blacksmith",
        "{2}{W}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                ObjectFilter::permanent().subtype("Equipment").you_control(),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you control an Equipment, draw a card."),
    )
}
