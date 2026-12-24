use crate::helpers::*;
use crate::ids::DIVINERS_PORTENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Diviner's Portent: Roll a d20 and add the number of cards in your hand.
// 1—14 | Draw X cards.
// 15+ | Scry X, then draw X cards.
pub fn card() -> CardDefinition {
    let draw_x = || Effect::DrawCards {
        player: PlayerRef::Controller,
        count: Amount::X,
    };
    CardDefinition::instant(DIVINERS_PORTENT, "Diviner's Portent", "{X}{U}{U}{U}").spell(
        vec![],
        // Rules 706.2 / 706.3a.
        Effect::roll_die(
            20,
            vec![
                (1, 14, draw_x()),
                (
                    15,
                    i32::MAX,
                    Effect::seq(vec![Effect::scry(Amount::X), draw_x()]),
                ),
            ],
        )
        .die_modifier(cards_in_your_hand()),
    )
}
