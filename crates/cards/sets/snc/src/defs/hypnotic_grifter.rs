use crate::helpers::*;
use crate::ids::HYPNOTIC_GRIFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hypnotic Grifter: {3}: This creature connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYPNOTIC_GRIFTER,
        "Hypnotic Grifter",
        "{U}",
        &["Human", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}")], vec![], Effect::connive())
            .with_text("{3}: This creature connives."),
    )
}
