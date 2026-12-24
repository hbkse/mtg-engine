use crate::helpers::*;
use crate::ids::FABLED_PASSAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fabled Passage: {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Then if you control four or more lands, untap that land.
pub fn card() -> CardDefinition {
    CardDefinition::land(FABLED_PASSAGE, "Fabled Passage").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                search_basic_lands(1, CardDestination::BattlefieldTapped).named("found"),
                Effect::when(
                    control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 4),
                    Effect::Untap(Objects::named("found")),
                ),
            ]),
        )
        .with_text("{T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Then if you control four or more lands, untap that land."),
    )
}
