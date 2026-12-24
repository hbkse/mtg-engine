use crate::ids::BUTCHERS_CLEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Butcher's Cleaver: Equipped creature gets +3/+0.
// As long as equipped creature is a Human, it has lifelink.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BUTCHERS_CLEAVER, "Butcher's Cleaver", "{3}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::grant(
            ObjectFilter::attached().subtype("Human"),
            Keyword::Lifelink,
        ))
}
