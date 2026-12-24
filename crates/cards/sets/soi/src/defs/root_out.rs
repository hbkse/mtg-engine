use crate::ids::ROOT_OUT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Root Out: Destroy target artifact or enchantment.
// Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROOT_OUT, "Root Out", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::investigate(),
        ]),
    )
}
