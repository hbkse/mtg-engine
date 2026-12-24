use crate::helpers::*;
use crate::ids::RAT_KING_PALE_PIPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rat King, Pale Piper: Menace
// Whenever Rat King or another nontoken creature you control leaves the battlefield, create a 1/1 black Rat creature token.
// {2}, Sacrifice a token: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAT_KING_PALE_PIPER, "Rat King, Pale Piper", "{3}{B}", &["Rat", "Avatar"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                // Rat King itself counts even if it's a token.
                Trigger::leaves_battlefield(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().token(false),
                ])),
                vec![],
                Effect::create_tokens(token("tmt", token_ids::RAT_1_1_BLACK), 1),
            )
            .with_text("Whenever Rat King or another nontoken creature you control leaves the battlefield, create a 1/1 black Rat creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().you_control().token(true)),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, Sacrifice a token: Draw a card."),
        )
}
