use crate::ids::BENALISH_FAITHBONDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Benalish Faithbonder: Vigilance
// Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_FAITHBONDER,
        "Benalish Faithbonder",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::enlist())
}
