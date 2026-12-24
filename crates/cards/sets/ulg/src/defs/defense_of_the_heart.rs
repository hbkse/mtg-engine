use crate::helpers::*;
use crate::ids::DEFENSE_OF_THE_HEART;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Defense of the Heart: At the beginning of your upkeep, if an opponent controls three or more creatures, sacrifice this enchantment, search your library for up to two creature cards, put those cards onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEFENSE_OF_THE_HEART, "Defense of the Heart", "{3}{G}")
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::AmountAtLeast { amount: count(opponents_creatures()), n: 3 }, vec![], Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Creature), 2, CardDestination::Battlefield)])).with_text("At the beginning of your upkeep, if an opponent controls three or more creatures, sacrifice this enchantment, search your library for up to two creature cards, put those cards onto the battlefield, then shuffle."))
}
