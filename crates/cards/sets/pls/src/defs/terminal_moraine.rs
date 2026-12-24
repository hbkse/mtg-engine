use crate::helpers::*;
use crate::ids::TERMINAL_MORAINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::mana::ManaType;

// Terminal Moraine: {T}: Add {C}.
// {2}, {T}, Sacrifice this land: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(TERMINAL_MORAINE, "Terminal Moraine")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            )
            .with_text("{2}, {T}, Sacrifice this land: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
        )
}
