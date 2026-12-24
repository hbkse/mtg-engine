use crate::ids::ARCHON_OF_CORONATION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Archon of Coronation: Flying
// When this creature enters, you become the monarch.
// As long as you're the monarch, damage doesn't cause you to lose life. (When a creature deals combat damage to you, its controller still becomes the monarch.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_CORONATION,
        "Archon of Coronation",
        "{4}{W}{W}",
        &["Archon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    // Rule 120.3a: the damage is still dealt.
    .with_ability(Ability::as_long_as(
        Condition::you_are_the_monarch(),
        StaticAbility::damage_costs_no_life(Who::You),
    ))
}
