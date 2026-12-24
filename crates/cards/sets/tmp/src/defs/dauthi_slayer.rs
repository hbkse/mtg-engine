use crate::ids::DAUTHI_SLAYER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dauthi Slayer: Shadow (This creature can block or be blocked by only creatures with shadow.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_SLAYER,
        "Dauthi Slayer",
        "{B}{B}",
        &["Dauthi", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
