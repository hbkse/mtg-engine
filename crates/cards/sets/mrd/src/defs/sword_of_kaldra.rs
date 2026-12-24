use crate::ids::SWORD_OF_KALDRA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Sword of Kaldra: Equipped creature gets +5/+5.
// Whenever equipped creature deals damage to a creature, exile that creature. (Exile it only if it's still on the battlefield.)
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SWORD_OF_KALDRA, "Sword of Kaldra", "{4}")
.with_subtypes(&["Equipment"])
.legendary()
.with_ability(Ability::equip("{4}"))
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness { filter: ObjectFilter::attached(), power: Amount::Fixed(5), toughness: Amount::Fixed(5) }))
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Creature), vec![], Effect::exile(Objects::TriggeringOther)).with_text("Whenever equipped creature deals damage to a creature, exile that creature. (Exile it only if it's still on the battlefield.)"))
}
