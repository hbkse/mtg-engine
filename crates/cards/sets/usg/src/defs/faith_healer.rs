use crate::ids::FAITH_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Faith Healer: Sacrifice an enchantment: You gain life equal to the sacrificed enchantment's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FAITH_HEALER, "Faith Healer", "{1}{W}", &["Human", "Cleric"], 1, 1)
.with_ability(Ability::activated(vec![Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Enchantment).you_control())], vec![], Effect::GainLife { player: PlayerRef::Controller, amount: Amount::Aggregate { over: Objects::PaidForCost, what: Aggregate::TotalManaValue } }).with_text("Sacrifice an enchantment: You gain life equal to the sacrificed enchantment's mana value."))
}
