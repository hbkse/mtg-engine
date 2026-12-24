use crate::helpers::*;
use crate::ids::OPAL_LAKE_GATEKEEPERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Opal Lake Gatekeepers: When this creature enters, if you control two or more Gates, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPAL_LAKE_GATEKEEPERS,
        "Opal Lake Gatekeepers",
        "{3}{U}",
        &["Vedalken", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().subtype("Gate"), 2),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text(
            "When this creature enters, if you control two or more Gates, you may draw a card.",
        ),
    )
}
