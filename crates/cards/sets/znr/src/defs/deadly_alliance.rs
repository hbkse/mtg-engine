use crate::helpers::*;
use crate::ids::DEADLY_ALLIANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deadly Alliance: This spell costs {1} less to cast for each creature in your party.
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEADLY_ALLIANCE, "Deadly Alliance", "{4}{B}")
        .with_ability(Ability::CostsLessBy(party_size()))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::Destroy(Objects::Target(0)),
        )
}
