use crate::helpers::*;
use crate::ids::ANCESTRAL_MASK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Ancestral Mask: Enchant creature
// Enchanted creature gets +2/+2 for each other enchantment on the battlefield.
pub fn card() -> CardDefinition {
    let each = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .other(),
            )),
            2,
        )
    };
    CardDefinition::aura(
        ANCESTRAL_MASK,
        "Ancestral Mask",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: each(),
        toughness: each(),
    }))
}
