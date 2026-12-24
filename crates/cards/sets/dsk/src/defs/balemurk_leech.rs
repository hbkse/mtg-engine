use crate::helpers::*;
use crate::ids::BALEMURK_LEECH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Balemurk Leech: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALEMURK_LEECH, "Balemurk Leech", "{1}{B}", &["Leech"], 2, 2)
        .with_ability(
            Ability::triggered(eerie(), vec![], lose(1, PlayerRef::EachOpponent))
                .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, each opponent loses 1 life."),
        )
}
