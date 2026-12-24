use crate::ids::GENERALS_KABUTO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::PreventionAmount;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// General's Kabuto: Equipped creature has shroud. (It can't be the target of spells or abilities.)
// Prevent all combat damage that would be dealt to equipped creature.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GENERALS_KABUTO, "General's Kabuto", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{2}"))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: Some(ObjectFilter::attached()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: None,
        }))
}
