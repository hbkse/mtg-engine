use crate::helpers::*;
use crate::ids::SONG_OF_EARENDIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Song of Eärendil: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Scry 2, then draw two cards.
// II — Create a Treasure token and a 2/2 blue Bird creature token with flying.
// III — Put a flying counter on each creature you control without flying.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SONG_OF_EARENDIL, "Song of Eärendil", "{3}{G}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![Effect::scry(2), Effect::draw(2)]),
            )
            .with_text("I — Scry 2, then draw two cards."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::create_together(vec![
                    Effect::create_tokens(token("ltc", token_ids::TREASURE), 1),
                    Effect::create_tokens(token("ltc", token_ids::BIRD_2_2_BLUE_FLYING), 1),
                ]),
            )
            .with_text(
                "II — Create a Treasure token and a 2/2 blue Bird creature token with flying.",
            ),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                put_counters(
                    Objects::Matching(creatures_you_control().without_keyword(Keyword::Flying)),
                    named("flying"),
                    1,
                ),
            )
            .with_text("III — Put a flying counter on each creature you control without flying."),
        )
}
