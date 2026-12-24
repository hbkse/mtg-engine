use crate::helpers::*;
use crate::ids::EBONY_OWL_NETSUKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ebony Owl Netsuke: At the beginning of each opponent's upkeep, if that player has seven or more cards in hand, this artifact deals 4 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EBONY_OWL_NETSUKE, "Ebony Owl Netsuke", "{2}")
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::Upkeep, Who::Opponent), Condition::AmountAtLeast { amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer)), n: 7 }, vec![], Effect::damage(4, DamageTo::Players(PlayerRef::Triggering))).with_text("At the beginning of each opponent's upkeep, if that player has seven or more cards in hand, this artifact deals 4 damage to that player."))
}
