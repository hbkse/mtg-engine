use crate::helpers::*;
use crate::ids::ANIMAL_BONEYARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Animal Boneyard: Enchant land
// Enchanted land has "{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness."
pub fn card() -> CardDefinition {
    CardDefinition::aura(ANIMAL_BONEYARD, "Animal Boneyard", "{2}{W}", ObjectFilter::permanent().with_type(CardType::Land))
    .with_ability(attached_has(Ability::activated(vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::creature())], vec![], Effect::GainLife { player: PlayerRef::Controller, amount: Amount::Quantity { of: Objects::PaidForCost, what: Quantity::Toughness } }).with_text("{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.")))
}
