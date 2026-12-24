use crate::helpers::*;
use crate::ids::MYR_ADAPTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Myr Adapter: This creature gets +1/+1 for each Equipment attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_ADAPTER, "Myr Adapter", "{3}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: count(equipment().attached_to_this()),
            toughness: count(equipment().attached_to_this()),
        }))
}
