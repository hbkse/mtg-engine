use crate::ids::TANGLESPAN_LOOKOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tanglespan Lookout: Whenever an Aura you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANGLESPAN_LOOKOUT,
        "Tanglespan Lookout",
        "{2}{G}",
        &["Satyr"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Aura").you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an Aura you control enters, draw a card."),
    )
}
