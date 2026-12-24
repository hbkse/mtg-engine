use crate::helpers::{mana, token};
use crate::ids::ATLA_PALANI_NEST_TENDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Atla Palani, Nest Tender: {2}, {T}: Create a 0/1 green Egg creature token with defender.
// Whenever an Egg you control dies, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATLA_PALANI_NEST_TENDER,
        "Atla Palani, Nest Tender",
        "{1}{R}{G}{W}",
        &["Human", "Shaman"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("c19", token_ids::EGG), 1),
        )
        .with_text("{2}, {T}: Create a 0/1 green Egg creature token with defender."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().subtype("Egg").you_control()),
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        )
        .with_text("Whenever an Egg you control dies, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
    )
}
