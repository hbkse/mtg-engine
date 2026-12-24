use crate::helpers::*;
use crate::ids::MIDNIGHT_RITUAL;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Midnight Ritual: Exile X target creature cards from your graveyard. For each creature card exiled this way, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIDNIGHT_RITUAL, "Midnight Ritual", "{X}{2}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::X)],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // "Exiled this way": the cards the exile moved (all of them
            // creature cards).
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("10e", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::named("exiled"),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
