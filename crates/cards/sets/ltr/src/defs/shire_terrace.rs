use crate::helpers::*;
use crate::ids::SHIRE_TERRACE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Shire Terrace: {T}: Add {C}.
// {1}, {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIRE_TERRACE, "Shire Terrace")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{1}, {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
