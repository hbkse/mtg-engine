use crate::helpers::search_basic_lands;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::mana::ManaCost;

/// A Lander token: a colorless Lander artifact token with "{2}, {T},
/// Sacrifice this token: Search your library for a basic land card, put it
/// onto the battlefield tapped, then shuffle."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Lander", &["Lander"]).with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{2}").unwrap()),
                Cost::Tap,
                Cost::SacrificeThis,
            ],
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
