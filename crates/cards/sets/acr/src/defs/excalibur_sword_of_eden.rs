use crate::helpers::*;
use crate::ids::EXCALIBUR_SWORD_OF_EDEN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Excalibur, Sword of Eden: This spell costs {X} less to cast, where X is the total mana value of historic permanents you control. (Artifacts, legendaries, and Sagas are historic.)
// Equipped creature gets +10/+0 and has vigilance.
// Equip legendary creature {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXCALIBUR_SWORD_OF_EDEN, "Excalibur, Sword of Eden", "{12}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::CostsLessBy(Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().you_control().historic()),
            what: Aggregate::TotalManaValue,
        }))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 10, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::EquipQuality {
            cost: cost("{2}"),
            filter: ObjectFilter::creature().supertype(Supertype::Legendary),
        })
}
