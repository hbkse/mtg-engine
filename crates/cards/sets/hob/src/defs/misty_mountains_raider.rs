use crate::ids::MISTY_MOUNTAINS_RAIDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Misty Mountains Raider: Whenever you attack, amass Goblins 2. (Put two +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTY_MOUNTAINS_RAIDER,
        "Misty Mountains Raider",
        "{4}{R}",
        &["Goblin", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::amass_you("Goblin", 2),
        )
        .with_text("Whenever you attack, amass Goblins 2."),
    )
}
