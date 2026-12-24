use crate::helpers::*;
use crate::ids::MARAUDING_LOOTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Marauding Looter: Raid — At the beginning of your end step, if you attacked this turn, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARAUDING_LOOTER,
        "Marauding Looter",
        "{2}{U}{R}",
        &["Human", "Pirate"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_attacked_this_turn(),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Raid — At the beginning of your end step, if you attacked this turn, you may draw a card. If you do, discard a card."),
    )
}
