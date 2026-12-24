use crate::helpers::*;
use crate::ids::RESISTANCE_SQUAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Resistance Squad: When this creature enters, if you control another Human, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESISTANCE_SQUAD,
        "Resistance Squad",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Human")
                    .other(),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you control another Human, draw a card."),
    )
}
