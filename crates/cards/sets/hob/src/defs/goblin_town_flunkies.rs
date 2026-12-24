use crate::ids::GOBLIN_TOWN_FLUNKIES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin-town Flunkies: Haste
// When this creature enters, amass Goblins 1. (Put a +1/+1 counter on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TOWN_FLUNKIES,
        "Goblin-town Flunkies",
        "{1}{R}",
        &["Goblin", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::amass_you("Goblin", 1))
            .with_text("When this creature enters, amass Goblins 1."),
    )
}
