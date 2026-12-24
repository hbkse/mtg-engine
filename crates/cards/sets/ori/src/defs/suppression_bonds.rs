use crate::ids::SUPPRESSION_BONDS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Suppression Bonds: Enchant nonland permanent. Enchanted permanent can't
// attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SUPPRESSION_BONDS,
        "Suppression Bonds",
        "{3}{W}",
        ObjectFilter::permanent().not_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
