use crate::helpers::*;
use crate::ids::SAGE_OF_THE_FALLS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sage of the Falls: Whenever this creature or another non-Human creature you control enters, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_THE_FALLS,
        "Sage of the Falls",
        "{4}{U}",
        &["Merfolk", "Wizard"],
        2,
        5,
    )
    .with_ability(
        // The non-Human qualifier applies to the other creatures only.
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().not_subtype("Human").other(),
            ])),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever this creature or another non-Human creature you control enters, you may draw a card. If you do, discard a card."),
    )
}
