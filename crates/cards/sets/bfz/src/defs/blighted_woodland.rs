use crate::helpers::*;
use crate::ids::BLIGHTED_WOODLAND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::mana::ManaType::Colorless;

// Blighted Woodland: {T}: Add {C}.
// {3}{G}, {T}, Sacrifice this land: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLIGHTED_WOODLAND, "Blighted Woodland")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(2, CardDestination::BattlefieldTapped),
            )
            .with_text("{3}{G}, {T}, Sacrifice this land: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle."),
        )
}
