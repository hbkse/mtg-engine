use crate::helpers::*;
use crate::ids::EZURIS_PREDATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ezuri's Predation: For each creature your opponents control, create a 4/4 green Phyrexian Beast creature token. Each of those tokens fights a different one of those creatures.
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::creature().opponent_controls();
    CardDefinition::sorcery(EZURIS_PREDATION, "Ezuri's Predation", "{5}{G}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call("creatures", Objects::Matching(theirs())),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("clb", token_ids::PHYREXIAN_BEAST_4_4_GREEN),
                Amount::named("creatures"),
            )
            .named("created"),
            Effect::FightDifferentOnes {
                fighters: Objects::named("created"),
                others: Objects::named("creatures"),
            },
        ]),
    )
}
