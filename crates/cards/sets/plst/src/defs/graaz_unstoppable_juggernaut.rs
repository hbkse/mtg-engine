use crate::helpers::*;
use crate::ids::GRAAZ_UNSTOPPABLE_JUGGERNAUT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Graaz, Unstoppable Juggernaut: Juggernauts you control attack each combat if able.
// Juggernauts you control can't be blocked by Walls.
// Other creatures you control have base power and toughness 5/3 and are Juggernauts in addition to their other creature types.
pub fn card() -> CardDefinition {
    let juggernauts = || {
        ObjectFilter::permanent()
            .subtype("Juggernaut")
            .you_control()
    };
    CardDefinition::creature(
        GRAAZ_UNSTOPPABLE_JUGGERNAUT,
        "Graaz, Unstoppable Juggernaut",
        "{8}",
        &["Juggernaut"],
        7,
        5,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: juggernauts(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: juggernauts(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Wall")),
    }))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: creatures_you_control().other(),
        changes: CharacteristicChanges {
            set_base_pt: Some((5, 3)),
            add_subtypes: vec!["Juggernaut".to_string()],
            ..Default::default()
        },
    }))
}
