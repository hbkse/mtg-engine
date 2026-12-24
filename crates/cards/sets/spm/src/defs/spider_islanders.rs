use crate::ids::SPIDER_ISLANDERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Spider-Islanders: Mayhem {1}{R} (You may cast this card from your graveyard for {1}{R} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_ISLANDERS,
        "Spider-Islanders",
        "{3}{R}",
        &["Spider", "Horror", "Citizen"],
        4,
        3,
    )
    .with_ability(Ability::mayhem("{1}{R}"))
}
