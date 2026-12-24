use crate::ids::PERILOUS_LANDSCAPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Perilous Landscape: {T}: Add {C}.
// {T}, Sacrifice this land: Search your library for a basic Island, Mountain, or Plains card, put it onto the battlefield tapped, then shuffle.
// Cycling {U}{R}{W} ({U}{R}{W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(PERILOUS_LANDSCAPE, "Perilous Landscape")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library()
                        .subtype("Island")
                        .subtype("Mountain")
                        .subtype("Plains"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{T}, Sacrifice this land: Search your library for a basic Island, Mountain, or Plains card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::cycling("{U}{R}{W}"))
}
