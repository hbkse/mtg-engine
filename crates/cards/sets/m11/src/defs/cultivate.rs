use crate::helpers::*;
use crate::ids::CULTIVATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cultivate: Search your library for up to two basic land cards, reveal those cards, put one onto the battlefield tapped and the other into your hand, then shuffle.
pub fn card() -> CardDefinition {
    // The cards found stay revealed in the library; one of them is chosen
    // for the battlefield, the other goes to the hand.
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(CULTIVATE, "Cultivate", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(2, CardDestination::Stay).named("found"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: found.clone(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::Matching(
                found.other_than(Objects::named("chosen")),
            )),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    )
}
