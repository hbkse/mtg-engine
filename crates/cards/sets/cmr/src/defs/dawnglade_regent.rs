use crate::ids::DAWNGLADE_REGENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dawnglade Regent: When this creature enters, you become the monarch.
// As long as you're the monarch, permanents you control have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNGLADE_REGENT,
        "Dawnglade Regent",
        "{5}{G}{G}",
        &["Elk"],
        8,
        8,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(Ability::as_long_as(
        Condition::you_are_the_monarch(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
}
