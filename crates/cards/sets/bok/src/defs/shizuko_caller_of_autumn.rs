use crate::ids::SHIZUKO_CALLER_OF_AUTUMN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Shizuko, Caller of Autumn: At the beginning of each player's upkeep, that player adds {G}{G}{G}. Until end of turn, they don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIZUKO_CALLER_OF_AUTUMN, "Shizuko, Caller of Autumn", "{1}{G}{G}", &["Snake", "Shaman"], 2, 3)
.legendary()
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::ForEachPlayer { players: PlayerRef::Triggering, effect: Box::new(Effect::ProduceMana { mana: ManaProduce::Fixed(vec![ManaType::Green; 3]), restriction: None, rider: None, persistent: true }) }).with_text("At the beginning of each player's upkeep, that player adds {G}{G}{G}. Until end of turn, they don't lose this mana as steps and phases end."))
}
