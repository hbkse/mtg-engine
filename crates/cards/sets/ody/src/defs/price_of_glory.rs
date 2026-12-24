use crate::ids::PRICE_OF_GLORY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Price of Glory: Whenever a player taps a land for mana, if it's not that player's turn, destroy that land.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRICE_OF_GLORY, "Price of Glory", "{2}{R}")
    .with_ability(Ability::triggered_if(Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)), Condition::Not(Box::new(Condition::SamePlayer(PlayerRef::Triggering, PlayerRef::ActivePlayer))), vec![], Effect::Destroy(Objects::Triggering)).with_text("Whenever a player taps a land for mana, if it's not that player's turn, destroy that land."))
}
