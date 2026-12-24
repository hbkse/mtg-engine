use crate::helpers::*;
use crate::ids::SOKENZAN_SPELLBLADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Sokenzan Spellblade: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// {1}{R}: This creature gets +X/+0 until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOKENZAN_SPELLBLADE, "Sokenzan Spellblade", "{4}{R}", &["Ogre", "Samurai", "Shaman"], 2, 3)
.with_ability(Ability::bushido(1))
.with_ability(Ability::activated(vec![mana("{1}{R}")], vec![], Effect::Pump { what: Objects::This, power: cards_in_your_hand(), toughness: Amount::Fixed(0) }).with_text("{1}{R}: This creature gets +X/+0 until end of turn, where X is the number of cards in your hand."))
}
