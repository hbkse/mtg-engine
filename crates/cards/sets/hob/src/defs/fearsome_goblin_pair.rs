use crate::ids::FEARSOME_GOBLIN_PAIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fearsome Goblin Pair: When this creature dies, amass Goblins 4. (Put four +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEARSOME_GOBLIN_PAIR,
        "Fearsome Goblin Pair",
        "{2}{B/R}",
        &["Goblin", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::amass_you("Goblin", 4))
            .with_text("When this creature dies, amass Goblins 4."),
    )
}
