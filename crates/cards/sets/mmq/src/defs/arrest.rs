use crate::ids::ARREST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Arrest: Enchant creature
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ARREST, "Arrest", "{2}{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        // Mana abilities included (rule 602.5).
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::attached(),
        )))
}
