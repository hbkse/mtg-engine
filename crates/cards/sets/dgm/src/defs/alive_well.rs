use crate::helpers::*;
use crate::ids::ALIVE_WELL;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Alive // Well
// Alive ({3}{G}, Sorcery): Create a 3/3 green Centaur creature token.
// Well ({W}, Sorcery): You gain 2 life for each creature you control.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = ALIVE_WELL;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Alive", "{3}{G}").spell(
            vec![],
            Effect::create_tokens(token("dgm", token_ids::CENTAUR_3_3_GREEN), 1),
        ),
        CardDefinition::sorcery(id, "Well", "{W}")
            .spell(
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(count(creatures_you_control())), 2),
                },
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
