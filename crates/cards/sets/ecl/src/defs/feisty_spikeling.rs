use crate::ids::FEISTY_SPIKELING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Feisty Spikeling: Changeling (This card is every creature type.)
// During your turn, this creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEISTY_SPIKELING,
        "Feisty Spikeling",
        "{1}{R/W}",
        &["Shapeshifter"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
