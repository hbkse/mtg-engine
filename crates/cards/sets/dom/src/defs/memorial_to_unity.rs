use crate::helpers::*;
use crate::ids::MEMORIAL_TO_UNITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;

// Memorial to Unity: This land enters tapped.
// {T}: Add {G}.
// {2}{G}, {T}, Sacrifice this land: Look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand. Then put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::land(MEMORIAL_TO_UNITY, "Memorial to Unity")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::add_mana(Green)))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{2}{G}, {T}, Sacrifice this land: Look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand. Then put the rest on the bottom of your library in a random order."),
        )
}
