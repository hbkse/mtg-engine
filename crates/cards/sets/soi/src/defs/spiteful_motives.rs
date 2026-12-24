use crate::ids::SPITEFUL_MOTIVES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spiteful Motives: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature gets +3/+0 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPITEFUL_MOTIVES,
        "Spiteful Motives",
        "{3}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
}
