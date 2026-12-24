use crate::helpers::*;
use crate::ids::ZUKO_EXILED_PRINCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Zuko, Exiled Prince: Firebending 3 (Whenever this creature attacks, add {R}{R}{R}. This mana lasts until end of combat.)
// {3}: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUKO_EXILED_PRINCE,
        "Zuko, Exiled Prince",
        "{3}{R}",
        &["Human", "Noble"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::firebending(3))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{3}"))],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("{3}: Exile the top card of your library. You may play that card this turn."),
    )
}
