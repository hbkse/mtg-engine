use crate::helpers::*;
use crate::ids::OVERWHELMING_REMORSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Overwhelming Remorse: This spell costs {1} less to cast for each creature card in your graveyard.
// Exile target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERWHELMING_REMORSE, "Overwhelming Remorse", "{4}{B}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(creature_card_in_your_graveyard()),
            condition: None,
        })
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::exile(Objects::Target(0)),
        )
}
