use crate::ids::CONTAMINATED_LANDSCAPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Contaminated Landscape: {T}: Add {C}.
// {T}, Sacrifice this land: Search your library for a basic Plains, Island, or Swamp card, put it onto the battlefield tapped, then shuffle.
// Cycling {W}{U}{B} ({W}{U}{B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(CONTAMINATED_LANDSCAPE, "Contaminated Landscape")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library()
                        .subtype("Plains")
                        .subtype("Island")
                        .subtype("Swamp"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{T}, Sacrifice this land: Search your library for a basic Plains, Island, or Swamp card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::cycling("{W}{U}{B}"))
}
