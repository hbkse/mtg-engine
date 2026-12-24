use crate::helpers::*;
use crate::ids::URZAS_CAVE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Urza's Cave: {T}: Add {C}.
// {3}, {T}, Sacrifice this land: Search your library for a land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(URZAS_CAVE, "Urza's Cave")
        .with_subtypes(&["Urza's", "Cave"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{3}, {T}, Sacrifice this land: Search your library for a land card, put it onto the battlefield tapped, then shuffle."),
        )
}
