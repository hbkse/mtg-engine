use crate::helpers::*;
use crate::ids::JOURNEYERS_KITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Journeyer's Kite: {3}, {T}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JOURNEYERS_KITE, "Journeyer's Kite", "{2}")
.with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            search_basic_lands(1, CardDestination::Hand),
        )
        .with_text("{3}, {T}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
