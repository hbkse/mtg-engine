use crate::helpers::*;
use crate::ids::POISON_TIP_ARCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Poison-Tip Archer: Reach (This creature can block creatures with flying.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Whenever another creature dies, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POISON_TIP_ARCHER,
        "Poison-Tip Archer",
        "{2}{B}{G}",
        &["Elf", "Archer"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever another creature dies, each opponent loses 1 life."),
    )
}
