use crate::ids::GATE_SMASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Gate Smasher: This Equipment can be attached only to a creature with toughness 4 or greater.
// Equipped creature gets +3/+0 and has trample.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GATE_SMASHER, "Gate Smasher", "{3}")
        .with_subtypes(&["Equipment"])
        // Rules 301.5c, 701.3b, 704.5n.
        .with_ability(Ability::Static(StaticAbility::AttachOnlyTo(
            ObjectFilter::creature().min_toughness(4),
        )))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        }))
        .with_ability(Ability::equip("{3}"))
}
