use crate::ids::BLINDING_POWDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::target::ObjectFilter;

// Blinding Powder: Equipped creature has "Unattach Blinding Powder: Prevent all combat damage that would be dealt to this creature this turn."
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLINDING_POWDER, "Blinding Powder", "{1}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(Ability::activated(vec![Cost::Unattach(ObjectFilter::permanent().granting_source())], vec![], DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).combat().effect())
    .with_text("Unattach Blinding Powder: Prevent all combat damage that would be dealt to this creature this turn.")) }))
}
