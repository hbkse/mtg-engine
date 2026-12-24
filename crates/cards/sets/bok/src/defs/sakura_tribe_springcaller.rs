use crate::ids::SAKURA_TRIBE_SPRINGCALLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;

// Sakura-Tribe Springcaller: At the beginning of your upkeep, add {G}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAKURA_TRIBE_SPRINGCALLER, "Sakura-Tribe Springcaller", "{3}{G}", &["Snake", "Shaman"], 2, 4)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::ProduceMana { mana: ManaProduce::Fixed(vec![ManaType::Green]), restriction: None, rider: None, persistent: true }).with_text("At the beginning of your upkeep, add {G}. Until end of turn, you don't lose this mana as steps and phases end."))
}
