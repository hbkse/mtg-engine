use crate::ids::MONK_IDEALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Monk Idealist: When this creature enters, return target enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONK_IDEALIST, "Monk Idealist", "{2}{W}", &["Human", "Monk", "Cleric"], 2, 2)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Enchantment).you_own())], Effect::ReturnToHand(Objects::Target(0))).with_text("When this creature enters, return target enchantment card from your graveyard to your hand."))
}
