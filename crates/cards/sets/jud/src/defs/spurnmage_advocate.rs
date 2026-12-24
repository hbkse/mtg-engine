use crate::helpers::*;
use crate::ids::SPURNMAGE_ADVOCATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spurnmage Advocate: {T}: Return two target cards from an opponent's graveyard to their hand. Destroy target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPURNMAGE_ADVOCATE, "Spurnmage Advocate", "{W}", &["Human", "Nomad"], 1, 1)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls()).exactly(Amount::Fixed(2)), TargetSpec::object(ObjectFilter::creature().attacking()).separate_word()], Effect::seq(vec![return_opponents_targeted_cards(), Effect::Destroy(Objects::Target(2))])).with_text("{T}: Return two target cards from an opponent's graveyard to their hand. Destroy target attacking creature."))
}
