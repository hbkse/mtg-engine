use crate::ids::SEETHING_LANDSCAPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Seething Landscape: {T}: Add {C}.
// {T}, Sacrifice this land: Search your library for a basic Island, Swamp, or Mountain card, put it onto the battlefield tapped, then shuffle.
// Cycling {U}{B}{R} ({U}{B}{R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SEETHING_LANDSCAPE, "Seething Landscape")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library()
                        .subtype("Island")
                        .subtype("Swamp")
                        .subtype("Mountain"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{T}, Sacrifice this land: Search your library for a basic Island, Swamp, or Mountain card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::cycling("{U}{B}{R}"))
}
