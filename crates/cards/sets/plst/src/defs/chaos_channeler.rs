use crate::helpers::*;
use crate::ids::CHAOS_CHANNELER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};

// Chaos Channeler: Wild Magic Surge — Whenever this creature attacks, roll a d20.
// 1—9 | Exile the top card of your library. You may play it this turn.
// 10—19 | Exile the top two cards of your library. You may play them this turn.
// 20 | Exile the top three cards of your library. You may play them this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAOS_CHANNELER,
        "Chaos Channeler",
        "{2}{R}{R}",
        &["Human", "Shaman"],
        4,
        3,
    )
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::when_attacks(Effect::roll_die(
            20,
            vec![
                (1, 9, may_play_top(1, None, PlayUntil::EndOfTurn)),
                (10, 19, may_play_top(2, None, PlayUntil::EndOfTurn)),
                (20, 20, may_play_top(3, None, PlayUntil::EndOfTurn)),
            ],
        ))
        .with_text("Wild Magic Surge — Whenever this creature attacks, roll a d20."),
    )
}
