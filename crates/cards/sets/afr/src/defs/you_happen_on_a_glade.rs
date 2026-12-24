use crate::helpers::*;
use crate::ids::YOU_HAPPEN_ON_A_GLADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// You Happen On a Glade: Choose one —
// • Journey On — Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.
// • Make Camp — Return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOU_HAPPEN_ON_A_GLADE, "You Happen On a Glade", "{2}{G}").modal(vec![
        (
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                2,
                CardDestination::Hand,
            ),
        ),
        (
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
