use crate::helpers::*;
use crate::ids::MARNEUS_CALGAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Marneus Calgar: Double strike
// Master Tactician — Whenever one or more tokens you control enter, draw a card.
// Chapter Master — {6}: Create two 2/2 white Astartes Warrior creature tokens with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARNEUS_CALGAR, "Marneus Calgar", "{2}{W}{U}{B}", &["Astartes", "Warrior"], 3, 5)
        .legendary()
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::new(EventKind::Entered).object(ObjectFilter::permanent().you_control().token(true))),
                vec![],
                Effect::draw(1),
            )
            .with_text("Master Tactician — Whenever one or more tokens you control enter, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}")],
                vec![],
                Effect::create_tokens(token("40k", token_ids::ASTARTES_WARRIOR_2_2_WHITE), 2),
            )
            .with_text("Chapter Master — {6}: Create two 2/2 white Astartes Warrior creature tokens with vigilance."),
        )
}
