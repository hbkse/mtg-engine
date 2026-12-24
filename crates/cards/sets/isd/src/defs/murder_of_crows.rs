use crate::helpers::*;
use crate::ids::MURDER_OF_CROWS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Murder of Crows: Flying
// Whenever another creature dies, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURDER_OF_CROWS,
        "Murder of Crows",
        "{3}{U}{U}",
        &["Bird"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            may_draw_then_discard(),
        )
        .with_text(
            "Whenever another creature dies, you may draw a card. If you do, discard a card.",
        ),
    )
}
