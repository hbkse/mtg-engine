use crate::helpers::*;
use crate::ids::SAKIKO_MOTHER_OF_SUMMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;

// Sakiko, Mother of Summer: Whenever a creature you control deals combat damage to a player, add that much {G}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAKIKO_MOTHER_OF_SUMMER, "Sakiko, Mother of Summer", "{4}{G}{G}", &["Snake", "Shaman"], 3, 3)
.legendary()
.with_ability(Ability::triggered(Trigger::deals_damage(creatures_you_control(), Some(true), DamageRecipient::Player(Who::Any)), vec![], Effect::ProduceMana { mana: ManaProduce::ChoiceCounted { options: vec![ManaType::Green], count: Amount::EventAmount }, restriction: None, rider: None, persistent: true }).with_text("Whenever a creature you control deals combat damage to a player, add that much {G}. Until end of turn, you don't lose this mana as steps and phases end."))
}
