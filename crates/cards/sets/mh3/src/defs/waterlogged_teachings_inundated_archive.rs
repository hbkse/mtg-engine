use crate::ids::WATERLOGGED_TEACHINGS_INUNDATED_ARCHIVE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Waterlogged Teachings: Search your library for an instant card or a card with flash, reveal it, put it into your hand, then shuffle.
// // Inundated Archive: This land enters tapped.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        WATERLOGGED_TEACHINGS_INUNDATED_ARCHIVE,
        "Waterlogged Teachings",
        "{3}{U/B}",
    )
    .spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::card_in_library().with_type(CardType::Instant),
                ObjectFilter::card_in_library().with_keyword(Keyword::Flash),
            ]),
            1,
            CardDestination::Hand,
        ),
    )
    .with_modal_back_face(
        CardDefinition::land(WATERLOGGED_TEACHINGS_INUNDATED_ARCHIVE, "Inundated Archive")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[
                ManaType::Blue,
                ManaType::Black,
            ])),
    )
}
