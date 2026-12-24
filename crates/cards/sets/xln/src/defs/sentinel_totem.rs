use crate::ids::SENTINEL_TOTEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sentinel Totem: When this artifact enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// {T}, Exile this artifact: Exile all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SENTINEL_TOTEM, "Sentinel Totem", "{1}")
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When this artifact enters, scry 1."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
            )
            .with_text("{T}, Exile this artifact: Exile all graveyards."),
        )
}
