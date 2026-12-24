use crate::helpers::*;
use crate::ids::KITSUNE_LOREWEAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Kitsune Loreweaver: {1}{W}: This creature gets +0/+X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITSUNE_LOREWEAVER, "Kitsune Loreweaver", "{1}{W}", &["Fox", "Cleric"], 2, 1)
.with_ability(Ability::activated(vec![mana("{1}{W}")], vec![], Effect::Pump { what: Objects::This, power: Amount::Fixed(0), toughness: cards_in_your_hand() }).with_text("{1}{W}: This creature gets +0/+X until end of turn, where X is the number of cards in your hand."))
}
