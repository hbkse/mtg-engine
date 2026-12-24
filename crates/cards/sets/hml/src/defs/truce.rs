use crate::helpers::*;
use crate::ids::TRUCE;
use mtg_engine_core::card::CardDefinition;

// Truce: Each player may draw up to two cards. For each card less than two a player draws this way, that player gains 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRUCE, "Truce", "{2}{W}")
        .spell(vec![], each_may_draw_two_or_gain_life())
}
