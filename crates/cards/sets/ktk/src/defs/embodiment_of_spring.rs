use crate::helpers::*;
use crate::ids::EMBODIMENT_OF_SPRING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Embodiment of Spring: {1}{G}, {T}, Sacrifice this creature: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMBODIMENT_OF_SPRING, "Embodiment of Spring", "{U}", &["Elemental"], 0, 3)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land).supertype(Supertype::Basic),
                1,
                CardDestination::BattlefieldTapped,
            ),
        )
        .with_text("{1}{G}, {T}, Sacrifice this creature: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
