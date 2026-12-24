use crate::ids::BRAVE_BRAWLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

// Brave Brawler: Lifelink
// Power-up — {4}{W}: Put two +1/+1 counters on this creature. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAVE_BRAWLER,
        "Brave Brawler",
        "{1}{W}",
        &["Human", "Warrior", "Hero"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(ManaCost::parse("{4}{W}").expect("a mana cost"))],
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Power-up — {4}{W}: Put two +1/+1 counters on this creature."),
    )
}
