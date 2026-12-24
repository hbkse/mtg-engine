use crate::ids::MARK_OF_SAKIKO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Mark of Sakiko: Enchant creature
// Enchanted creature has "Whenever this creature deals combat damage to a player, add that much {G}. Until end of turn, you don't lose this mana as steps and phases end."
pub fn card() -> CardDefinition {
    CardDefinition::aura(MARK_OF_SAKIKO, "Mark of Sakiko", "{1}{G}", ObjectFilter::creature())
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::ProduceMana { mana: ManaProduce::ChoiceCounted { options: vec![ManaType::Green], count: Amount::EventAmount }, restriction: None, rider: None, persistent: true })
    .with_text("Whenever this creature deals combat damage to a player, add that much {G}. Until end of turn, you don't lose this mana as steps and phases end.")) }))
}
