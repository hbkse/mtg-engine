use crate::helpers::*;
use crate::ids::SWORD_OF_FIRE_AND_ICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Sword of Fire and Ice: Equipped creature gets +2/+2 and has protection from red and from blue.
// Whenever equipped creature deals combat damage to a player, this Equipment deals 2 damage to any target and you draw a card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SWORD_OF_FIRE_AND_ICE, "Sword of Fire and Ice", "{3}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
.with_ability(have(ObjectFilter::attached(), protection_from(Color::Red)))
.with_ability(have(ObjectFilter::attached(), protection_from(Color::Blue)))
.with_ability(Ability::triggered(equipped_hits_player(), vec![TargetSpec::any_target()], Effect::seq(vec![Effect::damage(2, DamageTo::Target(0)), Effect::draw(1)])).with_text("Whenever equipped creature deals combat damage to a player, this Equipment deals 2 damage to any target and you draw a card."))
}
