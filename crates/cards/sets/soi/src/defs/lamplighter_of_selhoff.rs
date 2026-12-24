use crate::helpers::*;
use crate::ids::LAMPLIGHTER_OF_SELHOFF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lamplighter of Selhoff: When this creature enters, if you control another Zombie, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAMPLIGHTER_OF_SELHOFF,
        "Lamplighter of Selhoff",
        "{4}{U}",
        &["Zombie", "Horror"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(ObjectFilter::permanent().other().subtype("Zombie")),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("When this creature enters, if you control another Zombie, you may draw a card. If you do, discard a card."),
    )
}
