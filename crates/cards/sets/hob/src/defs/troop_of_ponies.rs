use crate::helpers::*;
use crate::ids::TROOP_OF_PONIES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Troop of Ponies: {2}, {T}, Sacrifice this creature: Search your library for up to two basic land cards, reveal them, put one onto the battlefield tapped and the other into your hand, then shuffle.
pub fn card() -> CardDefinition {
    // The cards found stay revealed in the library; one of them is chosen
    // for the battlefield, the other goes to the hand.
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::creature(TROOP_OF_PONIES, "Troop of Ponies", "{2}", &["Horse"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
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
                    }.named("chosen"),
                    Effect::ReturnToHand(Objects::Matching(found.other_than(Objects::named("chosen")))),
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
            .with_text("{2}, {T}, Sacrifice this creature: Search your library for up to two basic land cards, reveal them, put one onto the battlefield tapped and the other into your hand, then shuffle."),
        )
}
