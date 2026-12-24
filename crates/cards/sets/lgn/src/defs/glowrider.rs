use crate::ids::GLOWRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Glowrider: Noncreature spells cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLOWRIDER, "Glowrider", "{2}{W}", &["Human", "Cleric"], 2, 1)
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().not_type(CardType::Creature),
            amount: 1,
        }))
}
