use crate::helpers::*;
use crate::ids::LORD_DREGG_INSECT_INVADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lord Dregg, Insect Invader: Flying
// Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1 black Insect Warrior creature token with flying.
// {3}{G}, Sacrifice a token: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_DREGG_INSECT_INVADER,
        "Lord Dregg, Insect Invader",
        "{3}{B}",
        &["Insect", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            disappear(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::INSECT_WARRIOR), 1),
        )
        .with_text("Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1 black Insect Warrior creature token with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{G}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().token(true)),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{3}{G}, Sacrifice a token: Draw a card."),
    )
}
