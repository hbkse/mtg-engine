use crate::helpers::*;
use crate::ids::PULSEMAGE_ADVOCATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pulsemage Advocate: {T}: Return three target cards from an opponent's graveyard to their hand. Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PULSEMAGE_ADVOCATE, "Pulsemage Advocate", "{2}{W}", &["Human", "Cleric"], 1, 3)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls()).exactly(Amount::Fixed(3)), TargetSpec::object(creature_card_in_your_graveyard()).separate_word()], Effect::seq(vec![return_opponents_targeted_cards(), Effect::put_onto_battlefield(Objects::Target(3))])).with_text("{T}: Return three target cards from an opponent's graveyard to their hand. Return target creature card from your graveyard to the battlefield."))
}
