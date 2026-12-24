use crate::ids::HULL_BREACH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hull Breach: Choose one —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Destroy target artifact and target enchantment.
pub fn card() -> CardDefinition {
    let artifact = TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact));
    let enchantment =
        TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment));
    CardDefinition::sorcery(HULL_BREACH, "Hull Breach", "{R}{G}").modal(vec![
        (vec![artifact.clone()], Effect::Destroy(Objects::Target(0))),
        (
            vec![enchantment.clone()],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            // Rule 115.3: an artifact enchantment may be both targets.
            vec![artifact, enchantment.separate_word()],
            Effect::Destroy(Objects::EachTarget),
        ),
    ])
}
