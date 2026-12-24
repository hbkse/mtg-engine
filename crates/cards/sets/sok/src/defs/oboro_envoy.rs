use crate::helpers::*;
use crate::ids::OBORO_ENVOY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Oboro Envoy: Flying
// {2}, Return a land you control to its owner's hand: Target creature gets -X/-0 until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OBORO_ENVOY, "Oboro Envoy", "{3}{U}", &["Moonfolk", "Wizard"], 1, 3)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![mana("{2}"), Cost::return_permanent(ObjectFilter::permanent().with_type(CardType::Land).you_control())], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: Amount::Scaled(Box::new(cards_in_your_hand()), -1), toughness: Amount::Fixed(0) }).with_text("{2}, Return a land you control to its owner's hand: Target creature gets -X/-0 until end of turn, where X is the number of cards in your hand."))
}
