use crate::helpers::*;
use crate::ids::ALRUNDS_EPIPHANY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Alrund's Epiphany: Create two 1/1 blue Bird creature tokens with flying. Take an extra turn after this one. Exile Alrund's Epiphany.
// Foretell {4}{U}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALRUNDS_EPIPHANY, "Alrund's Epiphany", "{5}{U}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("khm", token_ids::BIRD_1_1_BLUE_FLYING), 2),
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
                // Rule 608.2n: exiled as it finishes resolving.
                Effect::exile(Objects::This),
            ]),
        )
        .with_ability(Ability::foretell("{4}{U}{U}"))
}
