use crate::helpers::*;
use crate::ids::INFERNAL_TUTOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, Together};

// Infernal Tutor: Reveal a card from your hand. Search your library for a card with the same name as that card, reveal it, put it into your hand, then shuffle.
// Hellbent — If you have no cards in hand, instead search your library for a card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFERNAL_TUTOR, "Infernal Tutor", "{1}{B}").spell(
        vec![],
        Effect::if_else(
            hellbent(),
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand().you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: Vec::<Together>::new(),
                }
                .named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::search_library(
                    ObjectFilter::card_in_library().shares(
                        SharedQuality::Name,
                        ObjectFilter::in_zone(FilterZone::Hand).among(Objects::named("revealed")),
                    ),
                    1,
                    CardDestination::Hand,
                ),
            ]),
        ),
    )
}
