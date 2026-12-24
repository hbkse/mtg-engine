use crate::ids::MARY_JANE_WATSON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mary Jane Watson: Whenever a Spider you control enters, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARY_JANE_WATSON,
        "Mary Jane Watson",
        "{1}{G/W}",
        &["Human", "Performer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::enters(ObjectFilter::permanent().subtype("Spider").you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a Spider you control enters, draw a card. This ability triggers only once each turn."),
    )
}
