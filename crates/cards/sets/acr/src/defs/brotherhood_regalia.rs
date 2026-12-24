use crate::helpers::*;
use crate::ids::BROTHERHOOD_REGALIA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Brotherhood Regalia: Equipped creature has ward {2}, is an Assassin in addition to its other types, and can't be blocked.
// Equip legendary creature {1}
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BROTHERHOOD_REGALIA, "Brotherhood Regalia", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{2}", 0)),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Assassin"]),
            ..Default::default()
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().supertype(Supertype::Legendary),
        })
        .with_ability(Ability::equip("{3}"))
}
