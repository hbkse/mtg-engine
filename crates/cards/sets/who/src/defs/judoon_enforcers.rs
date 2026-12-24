use crate::ids::JUDOON_ENFORCERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Judoon Enforcers: Trample
// No more than one creature can attack you each combat.
// Suspend 6—{1}{R}{W} (Rather than cast this card from your hand, you may pay {1}{R}{W} and exile it with six time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUDOON_ENFORCERS,
        "Judoon Enforcers",
        "{5}{R}{W}",
        &["Alien", "Rhino", "Soldier"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::MaxAttackersEachCombat {
        n: 1,
        defending: Some(Who::You),
    }))
    .suspend(6, "{1}{R}{W}")
}
