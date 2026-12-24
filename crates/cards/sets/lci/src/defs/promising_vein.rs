use crate::helpers::*;
use crate::ids::PROMISING_VEIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::mana::ManaType;

// Promising Vein: {T}: Add {C}.
// {1}, {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(PROMISING_VEIN, "Promising Vein")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            )
            .with_text("{1}, {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
