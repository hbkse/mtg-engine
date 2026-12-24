use crate::helpers::*;
use crate::ids::VINELASHER_ADEPT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Vinelasher Adept: Reach
// When this creature enters, put three +1/+1 counters on target creature.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINELASHER_ADEPT,
        "Vinelasher Adept",
        "{4}{G}{G}",
        &["Rhino", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one(Objects::Target(0), 3),
        )
        .with_text("When this creature enters, put three +1/+1 counters on target creature."),
    )
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
