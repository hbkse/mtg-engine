use crate::ids::SHELTERING_LANDSCAPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Sheltering Landscape: {T}: Add {C}.
// {T}, Sacrifice this land: Search your library for a basic Mountain, Forest, or Plains card, put it onto the battlefield tapped, then shuffle.
// Cycling {R}{G}{W} ({R}{G}{W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SHELTERING_LANDSCAPE, "Sheltering Landscape")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library()
                        .subtype("Mountain")
                        .subtype("Forest")
                        .subtype("Plains"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{T}, Sacrifice this land: Search your library for a basic Mountain, Forest, or Plains card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::cycling("{R}{G}{W}"))
}
