use crate::helpers::*;
use crate::ids::TAVERN_SCOUNDREL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Tavern Scoundrel: Whenever you win a coin flip, create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// {1}, {T}, Sacrifice another permanent: Flip a coin.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAVERN_SCOUNDREL,
        "Tavern Scoundrel",
        "{1}{R}",
        &["Human", "Rogue"],
        1,
        3,
    )
    .with_ability(
        // Rules 705.2 / 705.3: each called flip won.
        Ability::triggered(
            Trigger::On(EventFilter::won_flip(Who::You, true)),
            vec![],
            Effect::create_tokens(token("mh2", token_ids::TREASURE), 2),
        )
        .with_text("Whenever you win a coin flip, create two Treasure tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().other()),
            ],
            vec![],
            Effect::flip_coin(None, None),
        )
        .with_text("{1}, {T}, Sacrifice another permanent: Flip a coin."),
    )
}
