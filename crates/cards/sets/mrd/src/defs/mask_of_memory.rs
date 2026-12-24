use crate::helpers::*;
use crate::ids::MASK_OF_MEMORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mask of Memory: Whenever equipped creature deals combat damage to a player, you may draw two cards. If you do, discard a card.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MASK_OF_MEMORY, "Mask of Memory", "{2}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{1}"))
.with_ability(Ability::triggered(equipped_hits_player(), vec![], Effect::Optional { effect: Box::new(Effect::seq(vec![Effect::draw(2), discard(1)])) }).with_text("Whenever equipped creature deals combat damage to a player, you may draw two cards. If you do, discard a card."))
}
