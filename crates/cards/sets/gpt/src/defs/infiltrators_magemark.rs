use crate::ids::INFILTRATORS_MAGEMARK;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Infiltrator's Magemark: Enchant creature
// Creatures you control that are enchanted get +1/+1 and can't be blocked except by creatures with defender.
pub fn card() -> CardDefinition {
    let enchanted = || ObjectFilter::creature().you_control().enchanted(true);
    CardDefinition::aura(
        INFILTRATORS_MAGEMARK,
        "Infiltrator's Magemark",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(enchanted(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: enchanted(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().without_keyword(Keyword::Defender),
        ),
    }))
}
