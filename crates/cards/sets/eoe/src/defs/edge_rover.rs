use crate::helpers::*;
use crate::ids::EDGE_ROVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Edge Rover: Reach
// When this creature dies, each player creates a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(EDGE_ROVER, "Edge Rover", "{G}", &["Robot", "Scout"], 2, 2)
        .also_type(Artifact)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::when_dies(Effect::CreateTokens {
                player: PlayerRef::EachPlayer,
                token: Box::new(token("eoe", token_ids::LANDER)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            })
            .with_text("When this creature dies, each player creates a Lander token."),
        )
}
