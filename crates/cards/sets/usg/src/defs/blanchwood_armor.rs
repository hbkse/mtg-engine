use crate::ids::BLANCHWOOD_ARMOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Blanchwood Armor: Enchant creature. Enchanted creature gets +1/+1 for each Forest you control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BLANCHWOOD_ARMOR,
        "Blanchwood Armor",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().subtype("Forest").you_control()),
                what: Aggregate::Count,
            }),
            1,
        ),
        toughness: Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().subtype("Forest").you_control()),
                what: Aggregate::Count,
            }),
            1,
        ),
    }))
}
