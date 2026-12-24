use crate::helpers::*;
use crate::ids::BARON_BERTRAM_GRAYWATER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Baron Bertram Graywater: Whenever one or more tokens you control enter, create a 1/1 black Vampire Rogue creature token with lifelink. This ability triggers only once each turn.
// {1}{B}, Sacrifice another creature or artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARON_BERTRAM_GRAYWATER,
        "Baron Bertram Graywater",
        "{2}{W}{B}",
        &["Vampire", "Noble"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().token(true).you_control(),
            )),
            vec![],
            Effect::create_tokens(token("otj", token_ids::VAMPIRE_ROGUE), 1),
        )
        .with_text("Whenever one or more tokens you control enter, create a 1/1 black Vampire Rogue creature token with lifelink. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(artifact_or_creature().other()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{B}, Sacrifice another creature or artifact: Draw a card."),
    )
}
