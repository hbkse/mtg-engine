use crate::helpers::*;
use crate::ids::VEILED_CROCODILE;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Veiled Crocodile: When a player has no cards in hand, if this permanent is an enchantment, it becomes a 4/4 Crocodile creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VEILED_CROCODILE, "Veiled Crocodile", "{2}{U}")
// Rule 603.8: a state trigger.
.with_ability(wakes(Trigger::State(Condition::Any(vec![Condition::AmountEquals { amount: count(ObjectFilter::card_in_hand().you_own()), n: 0 }, Condition::AmountEquals { amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent)), n: 0 }])), becomes_creature(4, 4, &["Crocodile"], vec![]), "When a player has no cards in hand, if this permanent is an enchantment, it becomes a 4/4 Crocodile creature."))
}
