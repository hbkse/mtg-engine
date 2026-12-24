use crate::helpers::*;
use crate::ids::HOLISTIC_WISDOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Holistic Wisdom: {2}, Exile a card from your hand: Return target card from your graveyard to your hand if it shares a card type with the card exiled this way. (Artifact, battle, creature, enchantment, kindred, instant, land, planeswalker, and sorcery are card types.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOLISTIC_WISDOM, "Holistic Wisdom", "{1}{G}{G}")
    .with_ability(Ability::activated(vec![mana("{2}"), Cost::exile_cards(ObjectFilter::card_in_hand().you_own(), 1)], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())], Effect::when(Condition::Matches { what: Objects::Target(0), filter: ObjectFilter::card_in_graveyard().shares(SharedQuality::CardType, ObjectFilter::in_zone(FilterZone::Any).among(Objects::ExiledForCost)) }, Effect::ReturnToHand(Objects::Target(0)))).with_text("{2}, Exile a card from your hand: Return target card from your graveyard to your hand if it shares a card type with the card exiled this way."))
}
