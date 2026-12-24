use crate::helpers::*;
use crate::ids::NISSAS_PILGRIMAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nissa's Pilgrimage: Search your library for up to two basic Forest cards, reveal those cards, and put one onto the battlefield tapped and the rest into your hand. Then shuffle.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, search your library for up to three basic Forest cards instead of two.
pub fn card() -> CardDefinition {
    let search = |max: u32| {
        Effect::search_library(
            ObjectFilter::basic_land_card_in_library().subtype("Forest"),
            max,
            CardDestination::Stay,
        )
    };
    // The cards found stay revealed in the library; one of them is chosen
    // for the battlefield, the rest go to the hand.
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(NISSAS_PILGRIMAGE, "Nissa's Pilgrimage", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Spell mastery (rule 207.2c): an ability word.
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                search(3),
                search(2),
            )
            .named("found"),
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
