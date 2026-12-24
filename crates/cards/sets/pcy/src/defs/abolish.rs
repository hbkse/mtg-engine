use crate::helpers::*;
use crate::ids::ABOLISH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abolish: You may discard a Plains card rather than pay this spell's mana cost.
// Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABOLISH, "Abolish", "{1}{W}{W}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().subtype("Plains"),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
}
