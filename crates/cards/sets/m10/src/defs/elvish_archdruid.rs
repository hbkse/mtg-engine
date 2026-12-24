use crate::helpers::*;
use crate::ids::ELVISH_ARCHDRUID;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Elvish Archdruid: Other Elf creatures you control get +1/+1. {T}: Add {G} for each Elf you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_ARCHDRUID,
        "Elvish Archdruid",
        "{1}{G}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Elf").other(),
        1,
        1,
    ))
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::Per {
                mana: Green,
                filter: ObjectFilter::permanent().subtype("Elf").you_control(),
            }),
        )
    }))
}
