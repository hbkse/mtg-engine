use crate::helpers::*;
use crate::ids::BOTHERSOME_NOISEMAKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bothersome Noisemaker: Whenever you cast a noncreature spell, amass Goblins 1. (Put a +1/+1 counter on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOTHERSOME_NOISEMAKER,
        "Bothersome Noisemaker",
        "{1}{R}",
        &["Goblin", "Bard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::amass_you("Goblin", 1),
        )
        .with_text("Whenever you cast a noncreature spell, amass Goblins 1."),
    )
}
