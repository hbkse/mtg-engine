use crate::ids::STASIS_SNARE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stasis Snare: Flash. When this enchantment enters, exile target creature an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STASIS_SNARE, "Stasis Snare", "{1}{W}{W}")
        .with_keywords(&[Flash])
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        ).with_text("When this enchantment enters, exile target creature an opponent controls until this enchantment leaves the battlefield."))
}
