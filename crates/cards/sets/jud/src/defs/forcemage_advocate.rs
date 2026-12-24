use crate::helpers::*;
use crate::ids::FORCEMAGE_ADVOCATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forcemage Advocate: {T}: Return target card from an opponent's graveyard to their hand. Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FORCEMAGE_ADVOCATE, "Forcemage Advocate", "{1}{G}", &["Centaur", "Shaman"], 2, 1)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls()), TargetSpec::creature().separate_word()], Effect::seq(vec![return_opponents_targeted_cards(), plus_one_counter(Objects::Target(1))])).with_text("{T}: Return target card from an opponent's graveyard to their hand. Put a +1/+1 counter on target creature."))
}
