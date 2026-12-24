use crate::helpers::*;
use crate::ids::SKULLCAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Skullcage: At the beginning of each opponent's upkeep, this artifact deals 2 damage to that player unless they have exactly three or exactly four cards in hand.
pub fn card() -> CardDefinition {
    let holds = |n| Condition::AmountEquals {
        amount: count(ObjectFilter::card_in_hand().triggering_player_controls()),
        n,
    };
    CardDefinition::artifact(SKULLCAGE, "Skullcage", "{4}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Opponent), vec![], Effect::when(Condition::Not(Box::new(Condition::Any(vec![holds(3), holds(4)]))), Effect::damage(2, DamageTo::Players(PlayerRef::Triggering)))).with_text("At the beginning of each opponent's upkeep, this artifact deals 2 damage to that player unless they have exactly three or exactly four cards in hand."))
}
