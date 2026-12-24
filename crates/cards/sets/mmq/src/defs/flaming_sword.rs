use crate::ids::FLAMING_SWORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flaming Sword: Flash. Enchant creature
// Enchanted creature gets +1/+0 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FLAMING_SWORD,
        "Flaming Sword",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
}
