use crate::helpers::*;
use crate::ids::WINDRIDER_WIZARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Windrider Wizard: Flying
// Whenever you cast an instant, sorcery, or Wizard spell, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDRIDER_WIZARD,
        "Windrider Wizard",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    instant_or_sorcery_spell(),
                    ObjectFilter::spell().subtype("Wizard"),
                ]),
            ),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever you cast an instant, sorcery, or Wizard spell, you may draw a card. If you do, discard a card."),
    )
}
