use crate::helpers::*;
use crate::ids::BANISH_TO_ANOTHER_UNIVERSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Banish to Another Universe: Affinity for historic permanents (This spell costs {1} less to cast for each artifact, legendary, and/or Saga permanent you control.)
// When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BANISH_TO_ANOTHER_UNIVERSE, "Banish to Another Universe", "{4}{W}")
    .with_ability(Ability::Affinity(ObjectFilter::permanent().historic()))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Exile { what: Objects::Target(0), until_source_leaves: true },
        )
        .with_text("When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield."),
    )
}
