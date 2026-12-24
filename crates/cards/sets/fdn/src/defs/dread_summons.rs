use crate::helpers::*;
use crate::ids::DREAD_SUMMONS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dread Summons: Each player mills X cards. For each creature card put into a graveyard this way, you create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREAD_SUMMONS, "Dread Summons", "{X}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::X,
            }
            .named("milled"),
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fdn", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(Creature)
                            .among(Objects::named("milled")),
                    ),
                    what: Aggregate::Count,
                },
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
