use crate::helpers::*;
use crate::ids::ATSUSHI_THE_BLAZING_SKY;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};

// Atsushi, the Blazing Sky: Flying, trample
// When Atsushi dies, choose one —
// • Exile the top two cards of your library. Until the end of your next turn, you may play those cards.
// • Create three Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATSUSHI_THE_BLAZING_SKY,
        "Atsushi, the Blazing Sky",
        "{2}{R}{R}",
        &["Dragon", "Spirit"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_dies(),
            None,
            vec![
                (
                    vec![],
                    may_play_top(2, None, PlayUntil::EndOfYourNextTurn),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("neo", token_ids::TREASURE), 3),
                ),
            ],
            false,
        )
        .with_text("When Atsushi dies, choose one —\n• Exile the top two cards of your library. Until the end of your next turn, you may play those cards.\n• Create three Treasure tokens."),
    )
}
