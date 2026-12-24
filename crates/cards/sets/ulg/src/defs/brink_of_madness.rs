use crate::helpers::*;
use crate::ids::BRINK_OF_MADNESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brink of Madness: At the beginning of your upkeep, if you have no cards in hand, sacrifice this enchantment and target opponent discards their hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRINK_OF_MADNESS, "Brink of Madness", "{2}{B}{B}")
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::AmountEquals { amount: count(ObjectFilter::card_in_hand().you_control()), n: 0 }, vec![TargetSpec::opponent()], Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::Discard { player: PlayerRef::Target(0), count: None }])).with_text("At the beginning of your upkeep, if you have no cards in hand, sacrifice this enchantment and target opponent discards their hand."))
}
