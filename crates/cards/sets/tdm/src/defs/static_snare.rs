use crate::ids::STATIC_SNARE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Static Snare: Flash
// This spell costs {1} less to cast for each attacking creature.
// When this enchantment enters, exile target artifact or creature an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STATIC_SNARE, "Static Snare", "{4}{W}")
        .with_keywords(&[Keyword::Flash])
        // Every attacking creature counts, not only yours.
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(ObjectFilter::creature().attacking()),
            condition: None,
        })
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .opponent_controls(),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target artifact or creature an opponent controls until this enchantment leaves the battlefield."),
        )
}
