use crate::helpers::*;
use crate::ids::PANTHER_POUNCE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Panther Pounce: Target player investigates. Target creature gets +1/+0 and gains flying until end of turn. Untap it. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(PANTHER_POUNCE, "Panther Pounce", "{W}").spell(
        vec![TargetSpec::player(), TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 701.16a: that player creates a Clue.
            Effect::CreateTokens {
                player: PlayerRef::Target(0),
                token: Box::new(token("msh", token_ids::CLUE)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
            Effect::pump(1, 1, 0),
            Effect::gain_keyword(Objects::Target(1), Keyword::Flying),
            Effect::Untap(Objects::Target(1)),
        ]),
    )
}
