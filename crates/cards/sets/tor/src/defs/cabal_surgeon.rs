use crate::helpers::*;
use crate::ids::CABAL_SURGEON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cabal Surgeon: {2}{B}{B}, {T}, Exile two cards from your graveyard: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CABAL_SURGEON, "Cabal Surgeon", "{2}{B}{B}", &["Human", "Minion"], 2, 1)
    .with_ability(Ability::activated(vec![mana("{2}{B}{B}"), Cost::Tap, Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 2)], vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::ReturnToHand(Objects::Target(0))).with_text("{2}{B}{B}, {T}, Exile two cards from your graveyard: Return target creature card from your graveyard to your hand."))
}
