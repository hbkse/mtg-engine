use crate::helpers::*;
use crate::ids::TUSKERI_FIREWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Tuskeri Firewalker: Boast — {1}: Exile the top card of your library. You may play that card this turn. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUSKERI_FIREWALKER,
        "Tuskeri Firewalker",
        "{2}{R}",
        &["Human", "Berserker"],
        3,
        2,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{1}")],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text(
            "Boast — {1}: Exile the top card of your library. You may play that card this turn.",
        ),
    )
}
