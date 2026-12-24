use crate::helpers::*;
use crate::ids::SWORD_OF_LIGHT_AND_SHADOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Sword of Light and Shadow: Equipped creature gets +2/+2 and has protection from white and from black.
// Whenever equipped creature deals combat damage to a player, you gain 3 life and you may return up to one target creature card from your graveyard to your hand.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SWORD_OF_LIGHT_AND_SHADOW, "Sword of Light and Shadow", "{3}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
.with_ability(have(ObjectFilter::attached(), protection_from(Color::White)))
.with_ability(have(ObjectFilter::attached(), protection_from(Color::Black)))
.with_ability(Ability::triggered(equipped_hits_player(), vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()], Effect::seq(vec![Effect::gain_life(3), Effect::when(Condition::Matches { what: Objects::Target(0), filter: ObjectFilter::card_in_graveyard() }, Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::Target(0))) })])).with_text("Whenever equipped creature deals combat damage to a player, you gain 3 life and you may return up to one target creature card from your graveyard to your hand."))
}
