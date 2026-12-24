use crate::helpers::*;
use crate::ids::THRILL_KILL_DISCIPLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thrill-Kill Disciple: Squad—{1}, Discard a card. (As an additional cost to cast this spell, you may pay its squad cost any number of times. When this creature enters, create that many tokens that are copies of it.)
// When this creature dies, create a Junk token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRILL_KILL_DISCIPLE,
        "Thrill-Kill Disciple",
        "{2}{R}",
        &["Human", "Mercenary"],
        3,
        2,
    )
    .squad_with(vec![mana("{1}"), Cost::DiscardCard], "{1}, Discard a card")
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("pip", token_ids::JUNK), 1))
            .with_text("When this creature dies, create a Junk token."),
    )
}
