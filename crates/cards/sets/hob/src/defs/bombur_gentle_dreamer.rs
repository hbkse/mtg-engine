use crate::ids::BOMBUR_GENTLE_DREAMER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Bombur, Gentle Dreamer: Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// Bombur doesn't untap during your untap step unless you have an enduring story.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOMBUR_GENTLE_DREAMER,
        "Bombur, Gentle Dreamer",
        "{2}{R}",
        &["Dwarf", "Bard"],
        5,
        3,
    )
    .legendary()
    .with_ability(Ability::storied())
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::YouHaveEnduringStory)),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        },
    ))
}
