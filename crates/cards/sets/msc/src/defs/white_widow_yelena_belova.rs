use crate::helpers::*;
use crate::ids::WHITE_WIDOW_YELENA_BELOVA;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// White Widow, Yelena Belova: Deathtouch
// Whenever a creature you control with deathtouch deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITE_WIDOW_YELENA_BELOVA,
        "White Widow, Yelena Belova",
        "{1}{B}",
        &["Human", "Assassin", "Villain"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_keyword(Keyword::Deathtouch),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever a creature you control with deathtouch deals combat damage to a player, put a +1/+1 counter on it."),
    )
}
