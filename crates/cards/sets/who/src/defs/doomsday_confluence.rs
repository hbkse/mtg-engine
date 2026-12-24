use crate::helpers::*;
use crate::ids::DOOMSDAY_CONFLUENCE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Doomsday Confluence: Choose X. You may choose the same mode more than once.
// • Each player sacrifices a nonartifact creature of their choice.
// • Create a 3/3 black Dalek artifact creature token with menace.
// • Each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOOMSDAY_CONFLUENCE, "Doomsday Confluence", "{X}{X}{B}").modal_choose_x(
        true,
        vec![
            (
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature().not_type(CardType::Artifact),
                    count: Amount::Fixed(1),
                },
            ),
            (
                vec![],
                Effect::create_tokens(token("who", token_ids::DALEK), 1),
            ),
            (vec![], discard_for(1, PlayerRef::EachOpponent)),
        ],
    )
}
