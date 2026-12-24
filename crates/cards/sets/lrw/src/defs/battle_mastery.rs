use crate::ids::BATTLE_MASTERY;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Battle Mastery: Enchant creature
// Enchanted creature has double strike. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BATTLE_MASTERY,
        "Battle Mastery",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
}
