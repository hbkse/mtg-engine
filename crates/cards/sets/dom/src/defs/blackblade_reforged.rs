use crate::ids::BLACKBLADE_REFORGED;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Blackblade Reforged: Equipped creature gets +1/+1 for each land you control.
// Equip legendary creature {3}
// Equip {7}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLACKBLADE_REFORGED, "Blackblade Reforged", "{2}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(mtg_engine_core::ability::Ability::Static(
            mtg_engine_core::ability::StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: lands_you_control(),
                toughness: lands_you_control(),
            },
        ))
        .with_ability(mtg_engine_core::ability::Ability::EquipQuality {
            cost: mtg_engine_core::mana::ManaCost::parse("{3}").unwrap(),
            filter: ObjectFilter::creature().supertype(Supertype::Legendary),
        })
        .with_ability(mtg_engine_core::ability::Ability::equip("{7}"))
}

fn lands_you_control() -> mtg_engine_core::effect::Amount {
    mtg_engine_core::effect::Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: mtg_engine_core::effect::Aggregate::Count,
    }
}
