use crate::helpers::*;
use crate::ids::PEREGRINATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Peregrination: Search your library for up to two basic land cards, reveal those cards, and put one onto the battlefield tapped and the other into your hand. Shuffle, then scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(PEREGRINATION, "Peregrination", "{3}{G}").spell(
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
            Effect::scry(1),
        ]),
    )
}
