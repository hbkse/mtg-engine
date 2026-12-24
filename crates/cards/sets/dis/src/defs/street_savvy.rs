use crate::ids::STREET_SAVVY;
use mtg_engine_core::ability::{Ability, Evasion, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Street Savvy: Enchant creature
// Enchanted creature gets +0/+2 and can block creatures with landwalk abilities as though they didn't have those abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STREET_SAVVY,
        "Street Savvy",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(0),
        toughness: Amount::Fixed(2),
    }))
    // Rules 509.1b / 702.14c: every kind of landwalk.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::BlockAsThoughAttackersLacked(Evasion::Landwalk),
    }))
}
