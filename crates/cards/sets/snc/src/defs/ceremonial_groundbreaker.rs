use crate::ids::CEREMONIAL_GROUNDBREAKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Ceremonial Groundbreaker: Equipped creature gets +2/+1 and has trample.
// Equip Citizen {1}
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        CEREMONIAL_GROUNDBREAKER,
        "Ceremonial Groundbreaker",
        "{1}{G}{W}",
    )
    .with_subtypes(&["Equipment"])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Trample)),
    }))
    .with_ability(Ability::EquipQuality {
        cost: ManaCost::parse("{1}").unwrap(),
        filter: ObjectFilter::creature().subtype("Citizen"),
    })
    .with_ability(Ability::equip("{3}"))
}
